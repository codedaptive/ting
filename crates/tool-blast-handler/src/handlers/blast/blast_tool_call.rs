//! `Tool` methods: shared admission, then `handle_blast` on the project it opened.

use super::{blast_tool::BlastTool, handle_blast};
use ::server_core::protocol::{SessionCall, Tool, ToolCall, ToolResult};
use ::tool_support::checkpoint::with_answer_checkpoint_properties;
use serde_json::Value;

impl Tool for BlastTool {
    fn name(&self) -> &str {
        self.project.name
    }

    fn definition(&self) -> Value {
        with_answer_checkpoint_properties((self.project.definition)())
    }

    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        self.project.call_with_answer(call, false, handle_blast)
    }

    fn call_in_session(&self, call: &ToolCall, session: &SessionCall<'_>) -> Result<ToolResult, String> {
        self.project.call_with_session_answer(call, session, handle_blast)
    }
}
