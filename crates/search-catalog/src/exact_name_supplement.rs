//! `exact_name_supplement`: the fork's exact-name supplement of `searchNodes` (queries.ts:1849-1878).

use std::collections::HashSet;

use super::candidate::Candidate;
use super::candidate::CandidateFilters;
use super::node_catalog::NodeCatalog;
use search_text::is_js_whitespace;
use search_text::js_length;

/// Nodes looked up per term, as the fork's `LIMIT 20`.
const PER_TERM: usize = 20;

/// Make sure exact name matches are candidates (BM25 can bury a short exact name under many longer ones past the
/// FTS fetch limit). For each whitespace-separated term of the raw `query` (filters included) of 2+ UTF-16 units: up
/// to 20 nodes `filters` admits whose name equals the term ignoring ASCII case (SQLite's `lower(name) = lower(?)`;
/// `É` and `é` differ), in row order, are appended unless already present, each scored the best score in
/// `results` before the supplement. Does nothing when `results` is empty.
pub fn exact_name_supplement(
    catalog: &NodeCatalog,
    query: &str,
    filters: &CandidateFilters,
    results: &mut Vec<Candidate>,
) {
    if results.is_empty() {
        return;
    }
    let best = results
        .iter()
        .map(|c| c.score)
        .fold(f64::NEG_INFINITY, f64::max);
    let mut seen: HashSet<String> = results.iter().map(|c| c.id.clone()).collect();
    for term in query.split(is_js_whitespace).filter(|t| js_length(t) >= 2) {
        let Some(rows) = catalog.by_lower_name.get(&term.to_ascii_lowercase()) else {
            continue;
        };
        let admitted = rows
            .iter()
            .map(|&at| &catalog.rows[at])
            .filter(|row| filters.admits(row.kind, row.language, &row.name, &row.file_path))
            .take(PER_TERM);
        for row in admitted {
            if seen.insert(row.id.clone()) {
                results.push(Candidate {
                    id: row.id.clone(),
                    score: best,
                });
            }
        }
    }
}
