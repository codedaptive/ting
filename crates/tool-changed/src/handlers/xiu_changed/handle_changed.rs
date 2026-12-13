//! `handle_changed`: A4's answer for a caller with no fresh-sync handle.

use super::answer_changed;
use repo_state_worktrees::WorktreeIndexMismatch;
use ::server_core::protocol::ToolResult;
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};

/// `answer_changed` with no handle, the shape `ProjectTool` serves: no builder runs, so nothing is accepted.
pub fn handle_changed(
    project: &IndexedProject,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    answer_changed(project, args, None)
}
