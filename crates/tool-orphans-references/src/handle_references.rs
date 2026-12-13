//! `handle_references`: B1's answer for a caller with no fresh-sync handle.
//!
//! No sibling test: it only calls `answer_references`, which the integration tests in
//! crates/tessera/tests/tools/xiu_references.rs prove.

use super::answer_references;
use repo_state_worktrees::WorktreeIndexMismatch;
use ::server_core::protocol::ToolResult;
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};

/// `answer_references` with no handle, the shape `ProjectTool` serves: a stale file is not caught up, so it is listed
/// stale and its places are left out.
pub fn handle_references(
    project: &IndexedProject,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    answer_references(project, args, None)
}
