//! Search each bounded lexical term and reward nodes matching distinct terms.
use super::FindRelevantContextOptions;
use ::tool_support::project::IndexedProject;
use ::search::search::rank::SearchResult;
use ::search::search::scoring::extract_search_terms;
use std::collections::HashSet;
pub(super) fn context_text_matches(
    project: &IndexedProject,
    query: &str,
    members: &HashSet<String>,
    opts: &FindRelevantContextOptions,
) -> Result<Vec<SearchResult>, String> {
    let mut hits: Vec<(SearchResult, usize)> = Vec::new();
    for term in extract_search_terms(query, true)
        .into_iter()
        .filter(|t| !members.contains(&t.to_uppercase()))
        .take(128)
    {
        for r in project.search_nodes(
            &term,
            opts.text_node_kinds(),
            opts.search_limit.saturating_mul(2),
        )? {
            if let Some((old, n)) = hits.iter_mut().find(|(e, _)| e.node.id == r.node.id) {
                *n += 1;
                old.score = old.score.max(r.score);
            } else {
                hits.push((r, 1));
            }
        }
    }
    let mut hits = hits
        .into_iter()
        .map(|(mut r, n)| {
            r.score += (n - 1) as f64 * 5.0;
            r
        })
        .collect::<Vec<_>>();
    hits.sort_by(|a, b| b.score.total_cmp(&a.score));
    hits.truncate(opts.search_limit.saturating_mul(2));
    Ok(hits)
}
