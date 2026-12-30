use super::{SessionCall, ToolCall, ToolResult};
use serde_json::Value;

pub trait Tool: Send + Sync {
    fn name(&self) -> &str;

    fn definition(&self) -> Value;

    fn asks_for_queued_job(&self) -> bool {
        true
    }

    fn answers_without_builder(&self) -> bool {
        false
    }

    fn call(&self, call: &ToolCall) -> Result<ToolResult, String>;

    fn call_in_session(&self, call: &ToolCall, _session: &SessionCall<'_>) -> Result<ToolResult, String> {
        self.call(call)
    }
}
