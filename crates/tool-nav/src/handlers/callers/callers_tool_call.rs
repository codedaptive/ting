use super::{callers_tool::CallersTool, handle_callers_noting::handle_callers_noting};
use ::server_core::protocol::{SessionCall, Tool, ToolCall, ToolResult};
use ::tool_support::checkpoint::with_answer_checkpoint_properties;
use serde_json::Value;

impl Tool for CallersTool {
    fn name(&self) -> &str {
        self.project.name
    }

    fn definition(&self) -> Value {
        with_answer_checkpoint_properties((self.project.definition)())
    }

    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        self.project.call(call)
    }

    fn call_in_session(
        &self,
        call: &ToolCall,
        session: &SessionCall<'_>,
    ) -> Result<ToolResult, String> {
        let json = call.args.get("format").and_then(Value::as_str) == Some("json");
        self.project.call_with_saved_answer(
            call,
            session,
            json,
            |project, args, _mismatch, files, _| handle_callers_noting(project, args, files),
        )
    }
}
