//! Select the first source that supplies a candidate page.

use super::fts_candidate_page::fts_candidate_page;
use super::search_budgets::SearchBudgets;
use search_catalog::{
    filter_only_candidates, fuzzy_candidate_page, like_candidates, like_gate_rejects, Candidate,
    CandidateFilters, NodeCatalog,
};
use search_corpus_api::CorpusRead;
use search_text::js_length;
use graph_api::NodeReads;

pub(super) fn candidate_page(
    store: &dyn NodeReads,
    catalog: &NodeCatalog,
    reader: &mut Option<impl CorpusRead>,
    text: &str,
    layer_ids: &[String],
    filters: &CandidateFilters,
    budgets: &SearchBudgets,
    offset: usize,
) -> Result<Vec<Candidate>, String> {
    if text.is_empty() {
        return Ok(filter_only_candidates(
            catalog,
            filters,
            budgets.filter_only()?,
            offset,
        ));
    }
    // A rejected numeric FTS limit is caught by the fork (queries.ts:2214-2216),
    // but is not a sidecar failure: its empty page leaves the reader available for the next call.
    let found = reader.as_mut().map(|sidecar| {
        fts_candidate_page(
            store,
            catalog,
            sidecar,
            text,
            layer_ids,
            filters,
            || budgets.fts(),
            offset,
        )
    });
    let mut candidates = match found {
        Some(Ok(found)) => found,
        Some(Err(_)) => {
            *reader = None;
            Vec::new()
        }
        None => Vec::new(),
    };
    if candidates.is_empty() && js_length(text) >= 2 && !like_gate_rejects(catalog, text) {
        candidates = like_candidates(catalog, text, filters, budgets.like()?, offset);
    }
    if candidates.is_empty() && js_length(text) >= 3 {
        candidates = fuzzy_candidate_page(
            catalog,
            text,
            filters,
            || budgets.fuzzy_cap(),
            budgets.fuzzy_stop(),
        );
    }
    Ok(candidates)
}
