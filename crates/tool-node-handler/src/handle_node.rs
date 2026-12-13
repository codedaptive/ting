//! `handle_node`: answer `node`.

use serde_json::{Map, Value};

use ::server_core::protocol::ToolResult;
use repo_state_worktrees::WorktreeIndexMismatch;
use ::tool_support::project::IndexedProject;

use super::handle_node_js_offset::handle_node_js_offset;

/// The fork's `handleNode` on the call's own arguments: `args["offset"]`, when it is a JSON number, is the
/// JavaScript offset `handle_node_js_offset` reads (above 0, floored, never saturated).
pub fn handle_node(
    project: &IndexedProject,
    args: &Map<String, Value>,
    mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    handle_node_js_offset(project, args, args.get("offset").and_then(Value::as_f64), mismatch)
}
