//! `Tool` methods: shared admission, then `node`'s answer on the project it opened, with its tokens-saved estimate in
//! a session.

use super::{handle_node_in_session::handle_node_in_session, node_tool::NodeTool};
use ::server_core::protocol::{SessionCall, Tool, ToolCall, ToolResult};
use ::tool_support::checkpoint::with_answer_checkpoint_properties;
use serde_json::Value;

impl Tool for NodeTool {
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
        self.project.call_with_saved_answer(call, session, false, |project, args, mismatch, files| {
            handle_node_in_session(project, args, mismatch, session.fresh_sync, files)
        })
    }
}
