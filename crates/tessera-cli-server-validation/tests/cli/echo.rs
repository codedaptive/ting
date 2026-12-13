//! `Echo`, the fake `explore` of tests/cli's serve tests: it answers with the call's project path and
//! focus. tests/validation includes this file by path for its botlink tests.

use serde_json::{json, Value};
use ::server_core_tools::protocol::Tool;
use ::server_core_tools::protocol::ToolCall;
use ::server_core_tools::protocol::ToolResult;

pub(crate) struct Echo;

impl Tool for Echo {
    fn name(&self) -> &str {
        "explore"
    }
    fn definition(&self) -> Value {
        json!({"name": "explore", "description": "Echo.", "inputSchema": {"type": "object", "properties": {"projectPath": {"type": "string", "description": "p"}}}})
    }
    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        Ok(ToolResult::text(
            json!({"projectPath": call.project_path, "focus": call.focus}).to_string(),
        ))
    }
}
