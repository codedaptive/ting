//! `Tool` requires these methods together. The session entry tracks completed answers after project admission and
//! gives each its tokens-saved estimate (`ProjectTool::call_with_saved_answer`; server spec rules 24-28).
use crate::explore_tool::ExploreTool;
use crate::handle_explore_in_session::handle_explore_in_session;
use serde_json::Value;
use server_core::protocol::{SessionCall, Tool, ToolCall, ToolResult};
use tool_support_checkpoint::with_answer_checkpoint_properties;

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

    fn call_in_session(&self, call: &ToolCall, session: &SessionCall<'_>) -> Result<ToolResult, String> {
        let node_listed = session.allowlist.is_listed("node");
        self.project.call_with_saved_answer(call, session, false, |project, args, mismatch, files| {
            handle_explore_in_session(project, args, mismatch, session, node_listed, files)
        })
    }
}
