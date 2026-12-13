//! The trusted session focus as one handler reads it.

use crate::{focus_prefixes_for_index, SESSION_FOCUS_ARG};
use serde_json::{Map, Value};
use server_core::projects::ProjectHandle;
use tool_support_project::IndexedProject;

/// The fork's `focusPrefixesOfCall`. Only finding tools set `scopable`: `scope: "repo"` lifts their filter.
/// Callers and impact always cover the repo; their prefixes only partition the answer after traversal.
pub fn focus_prefixes_of_call(
    project: &IndexedProject,
    args: &Map<String, Value>,
    scopable: bool,
) -> Option<Vec<String>> {
    if scopable && args.get("scope").and_then(Value::as_str) == Some("repo") {
        return None;
    }
    let entries: Vec<String> = args
        .get(SESSION_FOCUS_ARG)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect();
    focus_prefixes_for_index(project.root(), &entries)
}
