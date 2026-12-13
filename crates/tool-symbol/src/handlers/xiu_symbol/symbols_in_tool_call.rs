//! `Tool` methods: shared admission, then `answer_symbols_in` on the project it opened.

use super::{answer_symbols_in, handle_symbols_in, symbols_in_tool::SymbolsInTool};
use ::tool_protocol::{SessionCall, Tool, ToolCall, ToolResult};
use ::tool_support::checkpoint::with_answer_checkpoint_properties;
use serde_json::Value;

impl Tool for SymbolsInTool {
    fn name(&self) -> &str {
        self.project.name
    }

    fn definition(&self) -> Value {
        with_answer_checkpoint_properties((self.project.definition)())
    }

    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        self.project
            .call_with_answer(call, false, handle_symbols_in)
    }

    fn call_in_session(
        &self,
        call: &ToolCall,
        session: &SessionCall<'_>,
    ) -> Result<ToolResult, String> {
        self.project
            .call_with_session_answer(call, session, |project, args, _| {
                answer_symbols_in(project, args, session.fresh_sync)
            })
    }
}
