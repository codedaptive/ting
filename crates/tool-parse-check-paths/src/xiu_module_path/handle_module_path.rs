//! `handle_module_path`: C1's answer in the shape `ProjectTool` serves.

use super::answer_module_path;
use repo_state_worktrees::WorktreeIndexMismatch;
use ::server_core::protocol::ToolResult;
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};

/// `answer_module_path` on the opened project, with no fresh-sync handle to lend; the worktree mismatch is not read,
/// as the answer names no symbol.
pub fn handle_module_path(
    project: &IndexedProject,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    answer_module_path(project, args, None)
}
