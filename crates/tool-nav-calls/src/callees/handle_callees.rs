//! `handle_callees`: answer `callees`.

use serde_json::{Map, Value};

use ::server_core::protocol::ToolResult;
use repo_state_worktrees::WorktreeIndexMismatch;
use ::tool_support::handlers::symbols::neighbour_answer;
use ::tool_support::handlers::symbols::NeighbourSide;
use ::tool_support::project::IndexedProject;

/// The fork's `handleCallees`: the callees of the definitions `symbol` names, through `neighbour_answer`. The
/// worktree notice is the caller's (`_mismatch` is unread).
pub fn handle_callees(
    project: &IndexedProject,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    neighbour_answer(project, args, NeighbourSide::Callees)
}
