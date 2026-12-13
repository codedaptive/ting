//! `search_hits`: the ranked hits of an unfocused `search`.

use super::scoped_search_hits;
use ::tool_support::project::IndexedProject;
use ::search::search::rank::SearchResult;

/// The project's search results for `query`, at most `limit`, optionally filtered by `kind` (`type` means
/// `type_alias`), with generated files last in stable order. This public helper applies no session focus;
/// the handler uses `scoped_search_hits` to overfetch before focus filtering. Read failures propagate.
pub fn search_hits(
    project: &IndexedProject,
    query: &str,
    kind: Option<&str>,
    limit: usize,
) -> Result<Vec<SearchResult>, String> {
    scoped_search_hits(project, query, kind, limit as f64, None).map(|(hits, _)| hits)
}
