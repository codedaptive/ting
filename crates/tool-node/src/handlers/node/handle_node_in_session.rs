use std::cell::RefCell;

use serde_json::{Map, Value};

use ::repo_state::WorktreeIndexMismatch;
use ::server_core::protocol::ToolResult;
use ::tool_support::checkpoint::BudgetedSync;
use ::tool_support::project::IndexedProject;

use super::node_answer::node_answer;

pub fn handle_node_in_session(
    project: &IndexedProject,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
    fresh_sync: Option<BudgetedSync<'_>>,
    files: &RefCell<Vec<String>>,
) -> ToolResult {
    node_answer(
        project,
        args,
        args.get("offset").and_then(Value::as_f64),
        fresh_sync,
        files,
    )
}
