//! `answer_changed`: Xiu's A4 answer, the accepted paths re-read into the index now.

use super::{changed_json, refusal_words};
use ::tool_protocol::ProjectHandle;
use ::tool_protocol::{FreshSync, FreshSyncError, ToolResult};
use ::tool_support::completeness::used_records;
use ::tool_support::handlers::{answer_json_in_one_state, error_result, OneStateAnswer};
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};

/// Said when no builder can re-read the paths: a bare call lends no handle, or the handle has no builder.
const NO_BUILDER: &str = "No builder runs for this session, so Ting cannot re-read these paths; nothing was accepted. Ask again through the server.";

/// Each named path's reason when another process holds the index's writer lock. The paths are refused, never
/// accepted: accepting promises a re-read (server spec rule 38) that this call did not do.
const CONTENDED: &str = "Another process is writing this index; ask again.";

/// Asks the lent builder to re-read the `paths` argument (repo-relative strings, passed once, as given and in order)
/// under the project's root, and answers `{"accepted", "refused", "changed"}` (rule 38 gives the first two), each refusal's
/// reason in plain words. When another process holds the writer lock, every named path is refused, in request order,
/// with that reason and `changed` 0. Both JSON answers are read in one state of the index after the builder returns
/// (`answer_json_in_one_state`, rules 53 and 54), so they end with the `indexState` that state shows and, when an
/// accepted path still differs on disk from its record, `staleFiles`. With no handle, or a handle with no builder, it
/// answers in plain words that nothing was accepted; a builder failure answers its message the same way; neither
/// reads the index. Only a `paths` that is not a non-empty array of non-empty strings is an error. A root with no
/// index never reaches here: project admission answers it.
pub fn answer_changed(
    project: &IndexedProject,
    args: &Map<String, Value>,
    fresh_sync: Option<&dyn FreshSync>,
) -> ToolResult {
    let Some(paths) = paths_arg(args) else {
        return error_result("paths must be a non-empty array of path strings");
    };
    let Some(fresh_sync) = fresh_sync else {
        return ToolResult::text(NO_BUILDER);
    };
    match fresh_sync.sync_paths(project.root(), &paths) {
        Ok(sync) => {
            let refused: Vec<(&str, &str)> = sync
                .refused
                .iter()
                .map(|refused| (refused.path.as_str(), refusal_words(refused.reason)))
                .collect();
            answer_in_state(project, changed_json(&sync.accepted, &refused, sync.changed), &sync.accepted)
        }
        Err(FreshSyncError::LockContended(_)) => {
            let refused: Vec<(&str, &str)> =
                paths.iter().map(|path| (path.as_str(), CONTENDED)).collect();
            answer_in_state(project, changed_json(&[], &refused, 0), &[])
        }
        Err(FreshSyncError::NoBuilder) => ToolResult::text(NO_BUILDER),
        Err(FreshSyncError::Failed(message)) => ToolResult::text(format!(
            "The builder could not re-read these paths ({message}); nothing was accepted. Ask again."
        )),
    }
}

/// `body` pretty-printed and read in one state of `project`'s index, with the `accepted` paths' records as the files
/// it used.
fn answer_in_state(project: &IndexedProject, body: Value, accepted: &[String]) -> ToolResult {
    answer_json_in_one_state(project, |project| OneStateAnswer::Answer {
        // Serializing a `Value` cannot fail: every key is a string.
        body: serde_json::to_string_pretty(&body).unwrap_or_default(),
        tail: String::new(),
        completeness: None,
        used: used_records(project, accepted.iter().map(String::as_str)),
    })
}

/// The `paths` argument when it is a non-empty array whose every item is a non-empty string.
fn paths_arg(args: &Map<String, Value>) -> Option<Vec<String>> {
    let items = args
        .get("paths")?
        .as_array()
        .filter(|items| !items.is_empty())?;
    items
        .iter()
        .map(|item| {
            item.as_str()
                .filter(|path| !path.is_empty())
                .map(str::to_string)
        })
        .collect()
}
