use serde_json::{json, Value};
use tool_protocol::{Tool, ToolCall, ToolResult};

/// A schema whose stale name must be replaced during listing.
pub struct Schema(pub &'static str, pub Value);

impl Tool for Schema {
    fn name(&self) -> &str {
        self.0
    }
    fn definition(&self) -> Value {
        json!({"name":"old", "inputSchema":self.1})
    }
    fn call(&self, _: &ToolCall) -> Result<ToolResult, String> {
        Err("listing only".into())
    }
}
