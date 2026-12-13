use super::GrepTool;
use server_core::protocol::{SessionCall, Tool, ToolCall, ToolResult};
use shared::sensitive_path::validate_project_path;
use tool_grep_query::answer_from_nearest;
use tool_support::checkpoint::with_answer_checkpoint_properties;
use serde_json::Value;

impl Tool for GrepTool {
    fn name(&self) -> &str {
        self.project.name
    }

    fn definition(&self) -> Value {
        with_answer_checkpoint_properties((self.project.definition)())
    }

    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        self.project
            .call_with_answer(call, false, |project, args, mismatch| {
                answer_from_nearest(call, project, args, mismatch, None, None, validate_project_path)
            })
    }

    fn call_in_session(
        &self,
        call: &ToolCall,
        session: &SessionCall<'_>,
    ) -> Result<ToolResult, String> {
        self.project
            .call_with_session_answer(call, session, |project, args, mismatch| {
                answer_from_nearest(
                    call,
                    project,
                    args,
                    mismatch,
                    session.cli_index_root,
                    session.cli_folder,
                    validate_project_path,
                )
            })
    }
}
