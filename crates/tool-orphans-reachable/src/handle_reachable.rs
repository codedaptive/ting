//! `handle_reachable`: B2's answer for a caller with no fresh-sync handle.
//!
//! No sibling test: it only calls `answer_reachable`, which the integration test
//! crates/tessera/tests/tools/xiu_reachable.rs proves.

use super::answer_reachable;
use repo_state_worktrees::WorktreeIndexMismatch;
use ::server_core::protocol::ToolResult;
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};

/// `answer_reachable` with no handle, the shape `ProjectTool` serves: a stale file is not caught up.
pub fn handle_reachable(
    project: &IndexedProject,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    answer_reachable(project, args, None)
}
