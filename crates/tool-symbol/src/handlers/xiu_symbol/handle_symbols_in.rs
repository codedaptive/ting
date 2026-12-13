//! `handle_symbols_in`: A2's answer for a caller with no fresh-sync handle.

use super::answer_symbols_in;
use repo_state_worktrees::WorktreeIndexMismatch;
use ::server_core::protocol::ToolResult;
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};

/// `answer_symbols_in` with no handle, the shape `ProjectTool` serves: a stale file is not caught up and answers
/// stale.
pub fn handle_symbols_in(
    project: &IndexedProject,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    answer_symbols_in(project, args, None)
}
