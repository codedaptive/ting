use super::{answer_changed, changed_tool::ChangedTool, handle_changed};
use ::server_core::protocol::{SessionCall, Tool, ToolCall, ToolResult};
use ::tool_support::checkpoint::with_answer_checkpoint_properties;
use ::tool_support::registry::call_data_folder;
use serde_json::Value;

impl Tool for ChangedTool {
    fn name(&self) -> &str {
        self.project.name
    }

    fn definition(&self) -> Value {
        with_answer_checkpoint_properties((self.project.definition)())
    }

    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        self.project.call_with_answer(call, false, handle_changed)
    }

    fn call_in_session(
        &self,
        call: &ToolCall,
        session: &SessionCall<'_>,
    ) -> Result<ToolResult, String> {
        let folder = call_data_folder(session.cli_index_root, session.cli_folder);
        self.project
            .call_with_budgeted_answer(call, session, |project, args, _, fresh_sync| {
                answer_changed(project, args, fresh_sync, folder.as_deref())
            })
    }
}
