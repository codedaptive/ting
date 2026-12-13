//! `Tool` methods: shared admission, then `search`'s answer on the project it opened.

use super::{handle_search_noting::handle_search_noting, search_tool::SearchTool};
use ::server_core::protocol::{SessionCall, Tool, ToolCall, ToolResult};
use ::tool_support::checkpoint::with_answer_checkpoint_properties;
use serde_json::Value;

impl Tool for SearchTool {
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
        self.project
            .call_with_saved_answer(call, session, false, |project, args, _mismatch, files| {
                handle_search_noting(project, args, files)
            })
    }
}
