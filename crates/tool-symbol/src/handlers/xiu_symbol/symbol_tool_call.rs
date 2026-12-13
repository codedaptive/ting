//! `Tool` methods: shared admission, then `answer_symbol` on the project it opened.

use super::{answer_symbol, handle_symbol, symbol_tool::SymbolTool};
use ::tool_protocol::{SessionCall, Tool, ToolCall, ToolResult};
use ::tool_support::checkpoint::with_answer_checkpoint_properties;
use serde_json::Value;

impl Tool for SymbolTool {
    fn name(&self) -> &str {
        self.project.name
    }

    fn definition(&self) -> Value {
        with_answer_checkpoint_properties((self.project.definition)())
    }

    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        self.project.call_with_answer(call, false, handle_symbol)
    }

    fn call_in_session(
        &self,
        call: &ToolCall,
        session: &SessionCall<'_>,
    ) -> Result<ToolResult, String> {
        self.project
            .call_with_session_answer(call, session, |project, args, _| {
                answer_symbol(project, args, session.fresh_sync)
            })
    }
}
