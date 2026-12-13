//! `handle_callers`: answer `callers`.

use std::cell::RefCell;

use serde_json::{Map, Value};

use repo_state_worktrees::WorktreeIndexMismatch;
use ::server_core::protocol::ToolResult;
use ::tool_support::project::IndexedProject;

use super::handle_callers_noting::handle_callers_noting;

/// The fork's `handleCallers`, as `handle_callers_noting` answers it, with the noted files dropped: the bare call
/// carries no tokens-saved estimate. The worktree notice is the caller's (`_mismatch` is unread).
pub fn handle_callers(
    project: &IndexedProject,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    handle_callers_noting(project, args, &RefCell::default())
}
