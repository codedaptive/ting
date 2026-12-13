//! JavaScript slicing and truncation detection for ranked query results.

use cli_nav_support::js_slice_end;
use ::search::search::rank::SearchResult;

/// The comparison uses the original numeric limit, not the clamped slice index.
pub(crate) fn cut_query_results(
    mut results: Vec<SearchResult>,
    limit: f64,
) -> (Vec<SearchResult>, bool) {
    let truncated = results
        .len()
        .to_string()
        .parse::<f64>()
        .unwrap_or(f64::INFINITY)
        > limit;
    results.truncate(js_slice_end(results.len(), limit));
    (results, truncated)
}
