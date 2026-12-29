use super::{answer_orphaned_by, handle_orphaned_by, OrphanedByTool};
use ::server_core::protocol::{SessionCall, Tool, ToolCall, ToolResult};
use ::tool_support::checkpoint::with_answer_checkpoint_properties;
use serde_json::Value;

impl Tool for OrphanedByTool {
    fn name(&self) -> &str {
        self.project.name
    }

    fn definition(&self) -> Value {
        with_answer_checkpoint_properties((self.project.definition)())
    }

    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        self.project
            .call_with_answer(call, false, handle_orphaned_by)
    }

    fn call_in_session(
        &self,
        call: &ToolCall,
        session: &SessionCall<'_>,
    ) -> Result<ToolResult, String> {
        self.project
            .call_with_budgeted_answer(call, session, |project, args, _, lent| {
                answer_orphaned_by(project, args, lent)
            })
    }
}
