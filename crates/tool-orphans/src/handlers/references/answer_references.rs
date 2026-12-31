use super::read_references::read_references;
use ::server_core::protocol::ToolResult;
use ::tool_support::checkpoint::BudgetedSync;
use ::tool_support::handlers::xiu::lookup_target;
use ::tool_support::handlers::{
    answer_json_in_one_state_caught_up, answer_json_judged_in_one_state, required_string,
    OneStateAnswer,
};
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};

pub fn answer_references(
    project: &IndexedProject,
    args: &Map<String, Value>,
    fresh_sync: Option<BudgetedSync<'_>>,
) -> ToolResult {
    let query = match required_string(args, "symbol") {
        Ok(query) => query,
        Err(error) => return error,
    };
    match args.get("format") {
        None => {}
        Some(Value::String(format)) if format == "json" => {}
        Some(Value::String(format)) => {
            return ToolResult::text(format!("✗ format must be json, got \"{format}\""))
        }
        Some(_) => return ToolResult::text("✗ format must be json.".to_string()),
    }
    match lookup_target(project, query, fresh_sync) {
        Ok(target) => {
            answer_json_in_one_state_caught_up(project, fresh_sync, |p| read_references(p, &target))
        }
        Err(miss) => answer_json_judged_in_one_state(project, |_| OneStateAnswer::Answer {
            body: serde_json::to_string_pretty(&miss).unwrap_or_default(),
            tail: String::new(),
            completeness: None,
            used: Vec::new(),
        }),
    }
}
