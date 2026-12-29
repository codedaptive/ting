use super::project_tool::ProjectTool;
use crate::checkpoint::BudgetedSync;
use crate::project::IndexedProject;
use ::repo_state::WorktreeIndexMismatch;
use ::server_core::protocol::{SessionCall, ToolCall, ToolResult};
use serde_json::{Map, Value};

impl ProjectTool {
    pub fn call_with_budgeted_answer(
        &self,
        call: &ToolCall,
        session: &SessionCall<'_>,
        answer: impl FnOnce(
            &IndexedProject,
            &Map<String, Value>,
            Option<&WorktreeIndexMismatch>,
            Option<BudgetedSync<'_>>,
        ) -> ToolResult,
    ) -> Result<ToolResult, String> {
        self.answer_call(
            call,
            session.has_builder,
            session.fresh_sync,
            session.cli_index_root,
            session.cli_folder,
            answer,
        )
    }
}
