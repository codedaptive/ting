use super::project_tool::ProjectTool;
use crate::project::IndexedProject;
use ::repo_state::WorktreeIndexMismatch;
use ::server_core::protocol::{ToolCall, ToolResult};
use serde_json::{Map, Value};

impl ProjectTool {
    pub fn call_with_answer(
        &self,
        call: &ToolCall,
        has_builder: bool,
        answer: impl FnOnce(
            &IndexedProject,
            &Map<String, Value>,
            Option<&WorktreeIndexMismatch>,
        ) -> ToolResult,
    ) -> Result<ToolResult, String> {
        self.answer_call(call, has_builder, None, None, None, |p, a, m, _| {
            answer(p, a, m)
        })
    }
}
