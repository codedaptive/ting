use super::answer_key_page::answer_key_page;
use super::candidate::Candidate;
use super::candidate_filters::CandidateFilters;
use super::node_catalog::NodeCatalog;
use crate::search::js_length;
use crate::search::query::bounded_edit_distance;
use crate::search::query::passes_name_filters;
use ::shared::Node;

const PER_NAME: usize = 5;

pub(crate) fn fuzzy_candidate_page(
    catalog: &NodeCatalog,
    text: &str,
    filters: &CandidateFilters,
    cap: impl FnOnce() -> usize,
    stop: usize,
    nodes_of: &dyn Fn(&[&str]) -> Result<Vec<Node>, String>,
) -> Result<Vec<Candidate>, String> {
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
        let admitted: Vec<usize> = rows
            .iter()
            .copied()
            .filter(|&r| {
                let row = &catalog.rows[r];
                filters.admits(row.kind, row.language, &row.name, &row.file_path)
            })
            .collect();
        for r in answer_key_page(catalog, [admitted], 0, PER_NAME, nodes_of)? {
            out.push(Candidate {
                id: catalog.rows[r].id.clone(),
                score: 1.0 / (1.0 + dist as f64),
            });
            if out.len() >= stop {
                break;
            }
        }
    }
    Ok(out)
}
