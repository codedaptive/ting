//! Stable ProjectAnswer entry: without a trusted session listing, follow-ups name only explore.
use crate::handle_explore_with_capabilities::handle_explore_with_capabilities;
use repo_state_worktrees::WorktreeIndexMismatch;
use serde_json::{Map, Value};
use server_core::protocol::ToolResult;
use std::cell::RefCell;
use tool_support_project::IndexedProject;

pub fn handle_explore(
    project: &IndexedProject,
    args: &Map<String, Value>,
    mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    handle_explore_with_capabilities(project, args, mismatch, false, &RefCell::default())
}
