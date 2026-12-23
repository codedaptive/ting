use super::candidate::Candidate;
use super::candidate_filters::CandidateFilters;
use super::node_catalog::NodeCatalog;
use ::store::Store;
use crate::search::corpus::SearchReader;
use super::fts_candidate_page::fts_candidate_page;

pub fn fts_candidates(
    store: &Store,
    catalog: &NodeCatalog,
    reader: &mut SearchReader,
    text: &str,
    filters: &CandidateFilters,
    limit: usize,
    offset: usize,
) -> Result<Vec<Candidate>, String> {
    let Some(corpus) = super::view_corpus_stats(store)? else {
        return Ok(Vec::new());
    };
    fts_candidate_page(
        store,
        catalog,
        reader,
        text,
        &[],
        corpus,
        filters,
        || Some((limit * 5).max(100)),
        offset,
    )
}
