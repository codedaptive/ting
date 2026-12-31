use serde_json::{Map, Value};

use ::repo_state::WorktreeIndexMismatch;
use ::server_core::protocol::ToolResult;
use ::tool_support::project::IndexedProject;

use super::{handle_status_with_measure, StatusLineage};

pub fn handle_status(
    project: &IndexedProject,
    args: &Map<String, Value>,
    mismatch: Option<&WorktreeIndexMismatch>,
    lineage: StatusLineage,
) -> ToolResult {
    handle_status_with_measure(project, args, mismatch, lineage, ::repo_state::changes_since_index)
}
