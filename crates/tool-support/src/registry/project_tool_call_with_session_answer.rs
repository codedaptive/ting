use super::project_tool::ProjectTool;
use crate::project::IndexedProject;
use ::repo_state::WorktreeIndexMismatch;
use ::server_core::protocol::{SessionCall, ToolCall, ToolResult};
use serde_json::{Map, Value};

impl ProjectTool {
    pub fn call_with_session_answer(
        &self,
        call: &ToolCall,
        session: &SessionCall<'_>,
        answer: impl FnOnce(
            &IndexedProject,
            &Map<String, Value>,
            Option<&WorktreeIndexMismatch>,
        ) -> ToolResult,
    ) -> Result<ToolResult, String> {
        self.call_with_budgeted_answer(call, session, |p, a, m, _| answer(p, a, m))
    }
}
