//! `search_nodes_core`: the shared `searchNodes` pipeline (queries.ts:1777-1914).

use search_api::SearchResult;
use std::collections::HashMap;

use super::candidate_page::candidate_page;
use super::SearchOptions;
use search_catalog::{
    exact_name_supplement, field_filters_can_match, Candidate, CandidateFilters, NodeCatalog,
};

use ::shared_model::Node;
use graph_api::{CatalogReads, IndexLayer, NodeReads, SegmentVocabReads};
use search_corpus_api::CorpusRead;

use search_query::field_filters_of;
use search_query::parse_query;
use search_query::passes_field_filters;
use search_scoring::search_score;
use search_scoring::PathRelevanceQuery;

use super::search_budgets::SearchBudgets;
use super::search_limit::SearchLimit;

/// Refresh and filter the catalog, choose candidates, supplement exact names, then rescore and cut nonempty queries.
/// `limit`, not `options.limit`, controls source budgets and the final cut; an FTS read failure drops the reader.
pub fn search_nodes_core(
    store: &(impl NodeReads + IndexLayer + CatalogReads),
    vocabulary: &dyn SegmentVocabReads,
    catalog: &mut NodeCatalog,
    reader: &mut Option<impl CorpusRead>,
    query: &str,
    options: &SearchOptions,
    limit: SearchLimit,
) -> Result<Vec<SearchResult>, String> {
    catalog.refresh(store, vocabulary)?;
    let parsed = parse_query(query);
    let filters = CandidateFilters {
        kinds: union(&options.kinds, &parsed.kinds),
        unknown_kind: options.unknown_kind,
        languages: union(&options.languages, &parsed.languages),
        fields: field_filters_of(&parsed),
    };
    if let Some(fields) = &filters.fields {
        if !field_filters_can_match(catalog, fields) {
            return Ok(Vec::new());
        }
    }
    let text = parsed.text.as_str();
    let budgets = SearchBudgets::of(limit, filters.fields.is_some());
    let layer_ids = options
        .layer_node_ids
        .as_deref()
        .map_or(&[][..], Vec::as_slice);
    let mut candidates = candidate_page(
        store,
        catalog,
        reader,
        text,
        layer_ids,
        &filters,
        &budgets,
        options.offset,
    )?;
    if !query.is_empty() {
        exact_name_supplement(catalog, query, &filters, &mut candidates);
    }
    let mut results = with_nodes(store, candidates)?;
    if let Some(fields) = &filters.fields {
        results.retain(|r| passes_field_filters(&r.node.name, &r.node.file_path, fields));
    }
    if results.is_empty() || query.is_empty() {
        return Ok(results);
    }
    let scoring_query = if text.is_empty() { query } else { text };
    let path_query = PathRelevanceQuery::new(scoring_query, options.project_name_tokens.as_ref());
    for result in &mut results {
        let deprioritized = options
            .deprioritized
            .as_ref()
            .is_some_and(|is| is(&result.node.file_path));
        result.score = search_score(
            result.score,
            &result.node,
            scoring_query,
            &path_query,
            deprioritized,
        );
    }
    results.sort_by(|a, b| b.score.total_cmp(&a.score));
    results.truncate(budgets.kept(results.len()));
    Ok(results)
}

/// `a` then the items of `b` not in it (the fork's `new Set([...a, ...b])`).
fn union<T: PartialEq + Clone>(a: &[T], b: &[T]) -> Vec<T> {
    let mut out = a.to_vec();
    for item in b {
        if !out.contains(item) {
            out.push(item.clone());
        }
    }
    out
}

/// The candidates' nodes in candidate order, read in one batch; a candidate whose node is gone is dropped.
fn with_nodes(store: &dyn NodeReads, candidates: Vec<Candidate>) -> Result<Vec<SearchResult>, String> {
    let ids: Vec<&str> = candidates.iter().map(|c| c.id.as_str()).collect();
    let mut nodes: HashMap<String, Node> = store
        .nodes_by_ids(&ids)
        .map_err(|err| format!("search: reading the hits: {err}"))?
        .into_iter()
        .map(|node| (node.id.clone(), node))
        .collect();
    Ok(candidates
        .into_iter()
        .filter_map(|c| {
            nodes.remove(&c.id).map(|node| SearchResult {
                node,
                score: c.score,
            })
        })
        .collect())
}
