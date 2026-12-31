use super::answer_key_page::answer_key_page;
use super::candidate::Candidate;
use super::candidate_filters::CandidateFilters;
use super::node_catalog::NodeCatalog;
use ::shared::Node;

pub fn filter_only_candidates(
    catalog: &NodeCatalog,
    filters: &CandidateFilters,
    limit: usize,
    offset: usize,
    nodes_of: &dyn Fn(&[&str]) -> Result<Vec<Node>, String>,
) -> Result<Vec<Candidate>, String> {
    let groups = catalog.names.iter().map(|name| {
        catalog.by_name[name]
            .iter()
            .copied()
            .filter(|&at| {
                let row = &catalog.rows[at];
                filters.admits(row.kind, row.language, &row.name, &row.file_path)
            })
            .collect()
    });
    let page = answer_key_page(catalog, groups, offset, limit, nodes_of)?;
    Ok(page
        .into_iter()
        .map(|at| Candidate {
            id: catalog.rows[at].id.clone(),
            score: 1.0,
        })
        .collect())
}
