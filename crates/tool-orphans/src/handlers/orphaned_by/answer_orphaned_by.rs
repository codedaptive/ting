use super::orphaned_by_read::orphaned_by_read;
use super::read_orphaned_by_args::read_orphaned_by_args;
use ::server_core::protocol::ToolResult;
use ::tool_support::checkpoint::BudgetedSync;
use ::tool_support::handlers::xiu::lookup_target;
use ::tool_support::handlers::{answer_json_in_one_state_caught_up, OneStateAnswer};
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};

pub fn answer_orphaned_by(
    project: &IndexedProject,
    args: &Map<String, Value>,
    fresh_sync: Option<BudgetedSync<'_>>,
) -> ToolResult {
    let queries = match read_orphaned_by_args(args) {
        Ok(queries) => queries,
        Err(refusal) => return refusal,
    };
    let mut set = Vec::new();
    for query in &queries {
        match lookup_target(project, query, fresh_sync) {
            Ok(node) => set.push(node),
            Err(miss) => {
                return answer_json_in_one_state_caught_up(project, fresh_sync, |_| alone(&miss))
            }
        }
    }
    answer_json_in_one_state_caught_up(project, fresh_sync, |p| orphaned_by_read(p, &set))
}

fn alone(miss: &Value) -> OneStateAnswer {
    OneStateAnswer::Answer {
        // Serializing a `Value` cannot fail: every key is a string.
        body: serde_json::to_string_pretty(miss).unwrap_or_default(),
        tail: String::new(),
        completeness: None,
        used: Vec::new(),
    }
}
