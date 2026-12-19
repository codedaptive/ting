use ::server_core::protocol::{SessionCall, Tool, ToolCall, ToolResult};
use serde_json::Value;

pub struct AsksNothing<T: Tool>(pub T);

impl<T: Tool> Tool for AsksNothing<T> {
    fn name(&self) -> &str {
        self.0.name()
    }

    fn definition(&self) -> Value {
        self.0.definition()
    }

    fn asks_for_queued_job(&self) -> bool {
        false
    }

    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        self.0.call(call)
    }

    fn call_in_session(
        &self,
        call: &ToolCall,
        session: &SessionCall<'_>,
    ) -> Result<ToolResult, String> {
        self.0.call_in_session(call, session)
    }
}
