//! An untracked explore answer using a trusted listing decision for follow-up text.
use crate::explore_parts::explore_parts;
use repo_state_worktrees::WorktreeIndexMismatch;
use serde_json::{Map, Value};
use server_core::protocol::ToolResult;
use std::cell::RefCell;
use tool_support_arguments::required_string;
use tool_support_project::IndexedProject;

/// Explore's answer with no session record. A missing or empty `query` is refused before any read, with no `Index:`
/// line; otherwise the answer is read in one state of the index and ends with its `Stale:` lines, a `Folder:` line when
/// the folder's revision has moved, and its `Index:` lines (`explore_parts`), with no sync lent, so neither a stale
/// file nor a moved revision is caught up: the stale files and, when the folder's revision has moved, the used files
/// that differ from the recorded one are listed stale. The files of the read's sections are noted into `files`.
/// `node_listed` says whether follow-up hints may name `node`.
pub fn handle_explore_with_capabilities(
    project: &IndexedProject,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
    node_listed: bool,
    files: &RefCell<Vec<String>>,
) -> ToolResult {
    match required_string(args, "query") {
        Ok(query) => explore_parts(project, query, args, None, node_listed, None, files).0,
        Err(result) => result,
    }
}
