use serde_json::{Map, Value};

use ::repo_state::WorktreeIndexMismatch;
use ::server_core::protocol::ToolResult;
use ::tool_support::handlers::answer_in_one_state;
use ::tool_support::project::{IndexedProject, StatusLineage};

use super::handle_status_result::handle_status_result;
use super::read_status_facts::read_status_facts;
use super::status_facts::StatusFacts;

pub fn handle_status(
    project: &IndexedProject,
    _args: &Map<String, Value>,
    mismatch: Option<&WorktreeIndexMismatch>,
    lineage: Option<StatusLineage>,
) -> ToolResult {
    answer_in_one_state(project, |p| {
        handle_status_result(
            read_status_facts(p).map(|facts| StatusFacts {
                lineage: lineage.clone(),
                ..facts
            }),
            mismatch,
        )
    })
}
