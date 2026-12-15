//! Test-only tools for the protocol's unit tests: one that echoes the call it receives, one that fails.

mod command;
mod probes;
mod schema;
pub use command::{RequestProbe, UncoveredAt};
pub use probes::{ProbeTool, SessionProbe};
pub use schema::Schema;

use tool_protocol::{Tool, ToolCall, ToolResult};
use serde_json::{json, Value};

/// Echoes its `ToolCall` as JSON text: `{"projectPath", "focus", "args", "anchorRoot"}`.
pub struct EchoTool {
    pub name: String,
}

impl Tool for EchoTool {
    fn name(&self) -> &str {
        &self.name
    }

    fn definition(&self) -> Value {
        json!({
            "name": self.name,
            "description": "Echoes the call.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "query": {"type": "string", "description": "Anything."},
                    "projectPath": {"type": "string", "description": "The root path."}
                },
                "required": ["query"]
            },
            "annotations": {"readOnlyHint": true}
        })
    }

    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        let echo = json!({
            "projectPath": call.project_path.to_str(),
            "focus": call.focus,
            "args": call.args,
            "anchorRoot": call.anchor.root.to_str(),
        });
        Ok(ToolResult::text(echo.to_string()))
    }
}

/// Fails every call with a fault message; its schema has no `projectPath` and no `required` list.
pub struct FailingTool;

impl Tool for FailingTool {
    fn name(&self) -> &str {
        "fail"
    }

    fn definition(&self) -> Value {
        json!({"name": "fail", "description": "Fails.", "inputSchema": {"type": "object", "properties": {}}})
    }

    fn call(&self, _call: &ToolCall) -> Result<ToolResult, String> {
        Err("boom".to_string())
    }
}

/// Builds an echo tool with the supplied registration name.
pub fn echo(name: &str) -> Box<dyn Tool> {
    Box::new(EchoTool { name: name.to_string() })
}
