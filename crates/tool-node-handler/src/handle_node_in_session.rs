//! `handle_node_in_session`: answer `node` in a session, catching a stale file up first.

use std::cell::RefCell;

use serde_json::{Map, Value};

use repo_state_worktrees::WorktreeIndexMismatch;
use ::server_core::protocol::{FreshSync, ToolResult};
use ::tool_support::project::IndexedProject;

use super::node_answer::node_answer;

/// `handle_node` with the session's fresh-sync handle: `args["offset"]`, when it is a JSON number, is the offset,
/// and `node_answer` catches the root up once when the answer used a file that differs on disk (server spec rules 36
/// and 55). `files` gets the files the settled answer used, for the tokens-saved estimate (rule 25). The
/// worktree notice is the caller's (`_mismatch` is unread).
pub fn handle_node_in_session(
    project: &IndexedProject,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
    fresh_sync: Option<&dyn FreshSync>,
    files: &RefCell<Vec<String>>,
) -> ToolResult {
    node_answer(project, args, args.get("offset").and_then(Value::as_f64), fresh_sync, files)
}
