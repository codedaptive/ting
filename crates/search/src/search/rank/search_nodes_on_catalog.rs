use super::candidate_page::candidate_page;
use super::keep_best_hits::keep_best_hits;
use super::search_budgets::SearchBudgets;
use super::{
    exact_name_supplement, field_filters_can_match, Candidate, CandidateFilters, NodeCatalog,
    SearchLimit, SearchOptions, SearchResult,
};
use crate::search::corpus::SearchReader;
use crate::search::query::{field_filters_of, parse_query, passes_field_filters};
use crate::search::scoring::{search_score, PathRelevanceQuery};
use ::shared::Node;
use ::store::Store;
use std::collections::HashMap;

pub fn search_nodes_on_catalog(
    store: &Store,
    catalog: &NodeCatalog,
    reader: &mut Option<SearchReader>,
    query: &str,
    options: &SearchOptions,
    limit: SearchLimit,
) -> Result<Vec<SearchResult>, String> {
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
    let nodes_of = |ids: &[&str]| {
        store
            .nodes_by_ids(ids)
            .map_err(|err| format!("search: reading tied candidates: {err}"))
    };
    let mut candidates = candidate_page(
        store,
        catalog,
        reader,
        text,
        layer_ids,
        options.view_totals,
        &filters,
        &budgets,
        options.offset,
        &nodes_of,
    )?;
    if !query.is_empty() {
        exact_name_supplement(catalog, query, &filters, &mut candidates, &nodes_of)?;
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
    let kept = budgets.kept(results.len());
    keep_best_hits(&mut results, kept);
    Ok(results)
}

fn union<T: PartialEq + Clone>(a: &[T], b: &[T]) -> Vec<T> {
    let mut out = a.to_vec();
    for item in b {
        if !out.contains(item) {
            out.push(item.clone());
        }
    }
    out
}

fn with_nodes(store: &Store, candidates: Vec<Candidate>) -> Result<Vec<SearchResult>, String> {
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
