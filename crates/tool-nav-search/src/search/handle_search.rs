//! `handle_search`: answer `search`.

use std::cell::RefCell;

use serde_json::{Map, Value};

use repo_state_worktrees::WorktreeIndexMismatch;
use ::server_core::protocol::ToolResult;
use ::tool_support::project::IndexedProject;

use super::handle_search_noting::handle_search_noting;

/// The fork's `handleSearch`, as `handle_search_noting` answers it, with the noted files dropped: the bare call
/// carries no tokens-saved estimate. The worktree notice is the caller's (`_mismatch` is unread).
pub fn handle_search(
    project: &IndexedProject,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    handle_search_noting(project, args, &RefCell::default())
}
