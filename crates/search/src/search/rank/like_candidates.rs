use std::collections::HashMap;

use super::answer_key_page::answer_key_page;
use super::candidate::Candidate;
use super::candidate_filters::CandidateFilters;
use super::like_gate_rejects::like_gate_rejects;
use super::node_catalog::NodeCatalog;
use super::sqlite_like::sqlite_like;
use ::shared::Node;

pub fn like_candidates(
    catalog: &NodeCatalog,
    text: &str,
    filters: &CandidateFilters,
    limit: usize,
    offset: usize,
    nodes_of: &dyn Fn(&[&str]) -> Result<Vec<Node>, String>,
) -> Result<Vec<Candidate>, String> {
    if like_gate_rejects(catalog, text) {
        return Ok(Vec::new());
    }
    let starts_with = format!("{text}%");
    let contains = format!("%{text}%");
    let mut graded: Vec<(f64, usize, usize)> = Vec::new();
    for (at, row) in catalog.rows.iter().enumerate() {
        let name_contains = sqlite_like(&contains, &row.name);
        let qualified_contains = sqlite_like(&contains, &row.qualified_name);
        let name_starts = sqlite_like(&starts_with, &row.name);
        if !(name_contains || qualified_contains || name_starts) {
            continue;
        }
        if !filters.admits(row.kind, row.language, &row.name, &row.file_path) {
            continue;
        }
        let grade = if row.name == text {
            1.0
        } else if name_starts {
            0.9
        } else if name_contains {
            0.8
        } else {
            0.7
        };
        graded.push((grade, row.name.chars().count(), at));
    }
    graded.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let grades: HashMap<usize, f64> = graded.iter().map(|&(grade, _, at)| (at, grade)).collect();
    let groups = graded
        .chunk_by(|a, b| (a.0, a.1) == (b.0, b.1))
        .map(|tied| tied.iter().map(|&(_, _, at)| at).collect());
    let page = answer_key_page(catalog, groups, offset, limit, nodes_of)?;
    Ok(page
        .into_iter()
        .map(|at| Candidate {
            id: catalog.rows[at].id.clone(),
            score: grades[&at],
        })
        .collect())
}
