use std::collections::HashSet;

use super::answer_key_page::answer_key_page;
use super::candidate::Candidate;
use super::candidate_filters::CandidateFilters;
use super::node_catalog::NodeCatalog;
use crate::search::is_js_whitespace;
use crate::search::js_length;
use ::shared::Node;

const PER_TERM: usize = 20;

pub fn exact_name_supplement(
    catalog: &NodeCatalog,
    query: &str,
    filters: &CandidateFilters,
    results: &mut Vec<Candidate>,
    nodes_of: &dyn Fn(&[&str]) -> Result<Vec<Node>, String>,
) -> Result<(), String> {
    if results.is_empty() {
        return Ok(());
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
        let admitted: Vec<usize> = rows
            .iter()
            .copied()
            .filter(|&at| {
                let row = &catalog.rows[at];
                filters.admits(row.kind, row.language, &row.name, &row.file_path)
            })
            .collect();
        for at in answer_key_page(catalog, [admitted], 0, PER_TERM, nodes_of)? {
            let id = &catalog.rows[at].id;
            if seen.insert(id.clone()) {
                results.push(Candidate {
                    id: id.clone(),
                    score: best,
                });
            }
        }
    }
    Ok(())
}
