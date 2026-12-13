//! `fuzzy_candidates`: the fork's `searchNodesFuzzy` (queries.ts:1985-2050), over the node catalog.

use super::candidate::Candidate;
use super::candidate::CandidateFilters;
use super::node_catalog::NodeCatalog;
use search_query::bounded_edit_distance;
use search_query::passes_name_filters;
use search_text::js_length;

/// The last fallback, when FTS and LIKE found nothing: names within a small edit distance of `text`, lowercased on
/// both sides (2 for a `text` over 4 UTF-16 units, else 1; `bounded_edit_distance`). The distinct names are tried in
/// byte order and kept in a stable sort by distance; without field filters only the first `max(limit * 2, 50)` are
/// looked up, with them every one whose name passes `name:`. Each name gives at most 5 of its nodes that pass
/// `filters`, in row order, scored `1 / (1 + distance)`, until `limit` nodes are found. No offset, as in the fork.
pub fn fuzzy_candidates(
    catalog: &NodeCatalog,
    text: &str,
    filters: &CandidateFilters,
    limit: usize,
) -> Vec<Candidate> {
    fuzzy_candidate_page(catalog, text, filters, || (limit * 2).max(50), limit)
}

/// Nodes looked up per surviving name, as the fork's `LIMIT 5`.
const PER_NAME: usize = 5;

/// The last fallback, when FTS and LIKE found nothing: names within a small edit distance of `text`, lowercased on
/// both sides (2 for a `text` over 4 UTF-16 units, else 1; `bounded_edit_distance`). The distinct names are tried in
/// byte order and kept in a stable sort by distance; without field filters only the first `cap()` are
/// looked up (`cap` is called only then, so a cap that would overflow is never computed with field filters),
/// with them every one whose name passes `name:`. Each name gives at most 5 of its nodes that pass
/// `filters`, in row order, scored `1 / (1 + distance)`, until `stop` nodes are found. No offset, as in the fork.
pub fn fuzzy_candidate_page(
    catalog: &NodeCatalog,
    text: &str,
    filters: &CandidateFilters,
    cap: impl FnOnce() -> usize,
    stop: usize,
) -> Vec<Candidate> {
    let lowered = text.to_lowercase();
    let max_dist = if js_length(&lowered) <= 4 { 1 } else { 2 };
    let mut near: Vec<(usize, usize)> = catalog
        .lowered_names
        .iter()
        .enumerate()
        .filter_map(|(at, name)| {
            let dist = bounded_edit_distance(name, &lowered, max_dist);
            (dist <= max_dist).then_some((at, dist))
        })
        .collect();
    near.sort_by_key(|&(_, dist)| dist);
    if filters.fields.is_none() {
        near.truncate(cap());
    }
    let mut out: Vec<Candidate> = Vec::new();
    for (at, dist) in near {
        if out.len() >= stop {
            break;
        }
        let name = &catalog.names[at];
        if let Some(fields) = &filters.fields {
            if !passes_name_filters(name, fields) {
                continue;
            }
        }
        let rows = catalog.by_name.get(name).map(Vec::as_slice).unwrap_or(&[]);
        let admitted = rows
            .iter()
            .map(|&r| &catalog.rows[r])
            .filter(|row| filters.admits(row.kind, row.language, &row.name, &row.file_path))
            .take(PER_NAME);
        for row in admitted {
            // Names are distinct, so a node is never offered twice; the fork's `seen` set never fires.
            out.push(Candidate {
                id: row.id.clone(),
                score: 1.0 / (1.0 + dist as f64),
            });
            if out.len() >= stop {
                break;
            }
        }
    }
    out
}
