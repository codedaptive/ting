//! CLI generated-file down-ranking without changing relevance order within a tier.

use ::search::search::rank::SearchResult;

/// Stable sorting puts handwritten files before generated files.
pub(crate) fn rank_query_results(
    mut results: Vec<SearchResult>,
    generated: &dyn Fn(&str) -> bool,
) -> Vec<SearchResult> {
    results.sort_by_key(|result| generated(&result.node.file_path));
    results
}
