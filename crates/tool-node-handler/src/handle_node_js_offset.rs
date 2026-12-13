//! `handle_node_js_offset`: answer `node` with the offset given as a JavaScript number.

use std::cell::RefCell;

use serde_json::{Map, Value};

use ::server_core::protocol::ToolResult;
use repo_state_worktrees::WorktreeIndexMismatch;
use ::tool_support::project::IndexedProject;

use super::node_answer::node_answer;

/// The fork's `handleNode`, with `offset` (a JavaScript number, such as the CLI's `parseInt` of `--offset`) read
/// in place of `args["offset"]`: `node_answer` with no fresh-sync handle, so a file that differs on disk is not
/// caught up and the single read is answered, its source left out and the file listed `Stale:` at the end. The
/// worktree notice is the caller's (`_mismatch` is unread).
pub fn handle_node_js_offset(
    project: &IndexedProject,
    args: &Map<String, Value>,
    offset: Option<f64>,
    _mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    node_answer(project, args, offset, None, &RefCell::default())
}
