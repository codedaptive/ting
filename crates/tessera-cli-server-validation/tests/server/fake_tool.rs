//! A fake tool for the server's integration test: it echoes the call it receives and counts its calls.

use serde_json::{json, Value};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use ::server_core_tools::protocol::Tool;
use ::server_core_tools::protocol::ToolCall;
use ::server_core_tools::protocol::ToolResult;

pub struct EchoTool {
    pub calls: Arc<AtomicUsize>,
}

impl Tool for EchoTool {
    fn name(&self) -> &str {
        "explore"
    }

    fn definition(&self) -> Value {
        json!({
            "name": "explore",
            "description": "Echoes the call.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "query": {"type": "string", "description": "Anything."},
                    "projectPath": {"type": "string", "description": "The root path."}
                },
                "required": ["query"]
            }
        })
    }

    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let echo = json!({
            "projectPath": call.project_path.to_str(),
            "focus": call.focus,
            "args": call.args,
        });
        Ok(ToolResult::text(echo.to_string()))
    }
}
