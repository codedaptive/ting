use super::read_reachable::read_reachable;
use crate::orphans::reach::FolderShape;
use ::server_core::protocol::ToolResult;
use ::tool_support::checkpoint::BudgetedSync;
use ::tool_support::folder::is_partial_index;
use ::tool_support::handlers::xiu::lookup_target;
use ::tool_support::handlers::{
    answer_json_in_one_state_caught_up, answer_json_judged_in_one_state, error_result,
    OneStateAnswer,
};
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};

pub fn answer_reachable(
    project: &IndexedProject,
    args: &Map<String, Value>,
    fresh_sync: Option<BudgetedSync<'_>>,
) -> ToolResult {
    let Some(query) = args
        .get("symbol")
        .and_then(Value::as_str)
        .filter(|query| !query.is_empty())
    else {
        return error_result("symbol must be a non-empty string");
    };
    match args.get("format") {
        None => {}
        Some(Value::String(format)) if format == "json" => {}
        Some(Value::String(format)) => {
            return ToolResult::text(format!("✗ format must be json, got \"{format}\""))
        }
        Some(_) => return ToolResult::text("✗ format must be json.".to_string()),
    }
    let target = match lookup_target(project, query, fresh_sync) {
        Ok(target) => target,
        Err(miss) => {
            let body = serde_json::to_string_pretty(&miss).unwrap_or_default();
            return answer_json_judged_in_one_state(project, |_| OneStateAnswer::Answer {
                body: body.clone(),
                tail: String::new(),
                completeness: None,
                used: Vec::new(),
            });
        }
    };
    answer_json_in_one_state_caught_up(project, fresh_sync, |project| {
        let shape = FolderShape {
            sparse: is_partial_index(project),
            has_base: project.has_base(),
        };
        read_reachable(project, &target, &shape)
    })
}
