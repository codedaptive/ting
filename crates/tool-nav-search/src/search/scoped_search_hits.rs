//! Ranked search candidates filtered and cut by session focus before generated-file ordering.

use tool_protocol::ProjectHandle;
use search_api::SearchResult;
use ::shared::NodeKind;
use ::tool_support::handlers::focus::in_focus;
use std::str::FromStr;

/// The fork's `handleSearch` candidate pipeline. Return hits plus whether the whole-repo candidate set was
/// nonempty, so outside-only and globally absent answers differ. Focused searches overfetch fivefold, capped
/// at 500, to prevent out-of-focus leaders consuming the requested slots. Preserve fractions through that
/// multiplication: integer conversion models the search's candidate slice, then filtering cuts to floor(limit).
/// Generated files sort last, stably, only within that final set. Read failures propagate to the handler.
pub(crate) fn scoped_search_hits(
    project: &dyn ProjectHandle,
    query: &str,
    kind: Option<&str>,
    limit: f64,
    prefixes: Option<&[String]>,
) -> Result<(Vec<SearchResult>, bool), String> {
    let kinds = match kind.filter(|k| !k.is_empty()) {
        None => Vec::new(),
        Some("type") => vec![NodeKind::TypeAlias],
        Some(other) => match NodeKind::from_str(other) {
            Ok(kind) => vec![kind],
            Err(_) => return Ok((Vec::new(), false)),
        },
    };
    let fetch = if prefixes.is_some() {
        (limit * 5.0).min(500.0)
    } else {
        limit
    };
    let mut hits = project.search().search_nodes(query, &kinds, fetch.floor() as usize)?;
    let found = !hits.is_empty();
    if prefixes.is_some() {
        hits.retain(|hit| in_focus(&hit.node.file_path, prefixes));
        hits.truncate(limit.floor() as usize);
    }
    if !hits.is_empty() {
        let paths: Vec<String> = hits.iter().map(|h| h.node.file_path.clone()).collect();
        let is_generated = graph_lookup::generated_files(project.graph(), &paths, |error| project.record_error(error));
        hits.sort_by_key(|h| is_generated(&h.node.file_path));
    }
    Ok((hits, found))
}
