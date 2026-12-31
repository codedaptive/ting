use super::status_tool::StatusTool;
use ::server_core::protocol::SessionCall;
use ::server_core::protocol::Tool;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolResult;
use serde_json::Value;

impl Tool for StatusTool {
    fn name(&self) -> &str {
        self.project.name()
    }

    fn definition(&self) -> Value {
        self.project.definition()
    }

    fn asks_for_queued_job(&self) -> bool {
        false
    }

    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        self.project.call(call)
    }

    fn call_in_session(
        &self,
        call: &ToolCall,
        session: &SessionCall<'_>,
    ) -> Result<ToolResult, String> {
        self.project.call_in_session(call, session)
    }
}
