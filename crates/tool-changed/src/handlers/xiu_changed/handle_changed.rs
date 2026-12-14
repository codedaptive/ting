//! `handle_changed`: A4's answer for a caller with no fresh-sync handle.

use tool_protocol::ProjectHandle;
use super::answer_changed;
use repo_state_worktrees::WorktreeIndexMismatch;
use ::tool_protocol::ToolResult;
use serde_json::{Map, Value};

/// `answer_changed` with no handle, the shape `ProjectTool` serves: no builder runs, so nothing is accepted.
pub fn handle_changed(
    project: &dyn ProjectHandle,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    answer_changed(project, args, None)
}
