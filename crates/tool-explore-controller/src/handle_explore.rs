//! Stable ProjectAnswer entry: without a trusted session listing, follow-ups name only explore.
use tool_protocol::ProjectHandle;
use crate::handle_explore_with_capabilities::handle_explore_with_capabilities;
use repo_state_worktrees::WorktreeIndexMismatch;
use serde_json::{Map, Value};
use tool_protocol::ToolResult;
use std::cell::RefCell;

pub fn handle_explore(
    project: &dyn ProjectHandle,
    args: &Map<String, Value>,
    mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    handle_explore_with_capabilities(project, args, mismatch, false, &RefCell::default())
}
