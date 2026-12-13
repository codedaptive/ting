//! `handle_orphaned_by`: B3's answer for a caller with no fresh-sync handle.
//!
//! No sibling test: it only calls `answer_orphaned_by`, which the integration tests in
//! crates/tessera/tests/tools/xiu_orphaned_by.rs prove.

use super::answer_orphaned_by;
use repo_state_worktrees::WorktreeIndexMismatch;
use ::server_core::protocol::ToolResult;
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};

/// `answer_orphaned_by` with no handle, the shape `ProjectTool` serves: a stale file is not caught up and is listed
/// stale.
pub fn handle_orphaned_by(
    project: &IndexedProject,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    answer_orphaned_by(project, args, None)
}
