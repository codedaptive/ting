use super::{explore_tool::ExploreTool, handle_explore_in_session::handle_explore_in_session};
use ::server_core::protocol::SessionCall;
use ::server_core::protocol::Tool;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolResult;
use ::tool_support::checkpoint::with_answer_checkpoint_properties;
use serde_json::Value;

impl Tool for ExploreTool {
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
        let node_listed = session.allowlist.is_listed("node");
        self.project.call_with_saved_answer(
            call,
            session,
            false,
            |project, args, mismatch, files, lent| {
                handle_explore_in_session(
                    project,
                    args,
                    mismatch,
                    session,
                    node_listed,
                    lent,
                    files,
                )
            },
        )
    }
}
