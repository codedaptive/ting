use super::fts_candidate_page::fts_candidate_page;
use super::fuzzy_candidate_page::fuzzy_candidate_page;
use super::like_gate_rejects::like_gate_rejects;
use super::search_budgets::SearchBudgets;
use super::Fts5CorpusStats;
use super::{filter_only_candidates, like_candidates, Candidate, CandidateFilters, NodeCatalog};
use crate::search::corpus::SearchReader;
use crate::search::js_length;
use ::store::Store;

pub(super) fn candidate_page(
    store: &Store,
    catalog: &NodeCatalog,
    reader: &mut Option<SearchReader>,
    text: &str,
    layer_ids: &[String],
    view_totals: Option<Fts5CorpusStats>,
    filters: &CandidateFilters,
    budgets: &SearchBudgets,
    offset: usize,
) -> Result<Vec<Candidate>, String> {
    if text.is_empty() {
        return Ok(filter_only_candidates(catalog, filters, budgets.filter_only()?, offset));
    }
    let found = reader.as_mut().map(|sidecar| {
        fts_candidate_page(
            store,
            catalog,
            sidecar,
            text,
            layer_ids,
            view_totals,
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
