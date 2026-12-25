use super::candidate::Candidate;
use super::candidate_filters::CandidateFilters;
use super::fuzzy_candidate_page::fuzzy_candidate_page;
use super::node_catalog::NodeCatalog;
use ::shared::Node;

pub fn fuzzy_candidates(
    catalog: &NodeCatalog,
    text: &str,
    filters: &CandidateFilters,
    limit: usize,
    nodes_of: &dyn Fn(&[&str]) -> Result<Vec<Node>, String>,
) -> Result<Vec<Candidate>, String> {
    fuzzy_candidate_page(catalog, text, filters, || (limit * 2).max(50), limit, nodes_of)
}
