//! The search answer when candidates exist but none are inside the session's focus.

use crate::SESSION_FOCUS_ARG;
use serde_json::{Map, Value};

/// The fork's `nothingInFocusText`: name index-relative prefixes, or the session's repo-relative entries
/// when focus and index are disjoint, then explain the one-call repo override.
pub fn nothing_in_focus_text(args: &Map<String, Value>, prefixes: &[String]) -> String {
    let session: Vec<String> = args
        .get(SESSION_FOCUS_ARG)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect();
    let directories = if prefixes.is_empty() { &session } else { prefixes };
    format!(
        "No results inside this session's focus ({}). Pass scope: \"repo\" to search the whole repository.",
        directories.join(", ")
    )
}
