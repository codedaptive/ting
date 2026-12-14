//! `handle_symbol`: A1's answer for a caller with no fresh-sync handle.

use tool_protocol::ProjectHandle;
use super::answer_symbol;
use repo_state_worktrees::WorktreeIndexMismatch;
use ::tool_protocol::ToolResult;
use serde_json::{Map, Value};

/// `answer_symbol` with no handle, the shape `ProjectTool` serves: a stale file is not caught up and answers stale.
pub fn handle_symbol(
    project: &dyn ProjectHandle,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    answer_symbol(project, args, None)
}
