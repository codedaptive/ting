//! `ProjectTool::call_with_answer`: the shared project path for a caller with no fresh-sync handle.
use tool_protocol::ProjectHandle;
use crate::project_tool::ProjectTool;
use graph_data::WorktreeIndexMismatch;
use serde_json::{Map, Value};
use tool_protocol::{ToolCall, ToolResult};

impl ProjectTool {
    /// `answer_call` with no sync handle: a `fresh: true` wait only measures, as the fork's without a
    /// builder, and reports the index read-only when files are pending. `has_builder` still selects the
    /// index root. Session adapters with a handle use `call_with_session_answer`.
    pub fn call_with_answer(
        &self,
        call: &ToolCall,
        has_builder: bool,
        answer: impl FnOnce(&dyn ProjectHandle, &Map<String, Value>, Option<&WorktreeIndexMismatch>) -> ToolResult,
    ) -> Result<ToolResult, String> {
        self.answer_call(call, has_builder, None, None, None, |handle, args, mismatch| {
            answer(handle.as_ref(), args, mismatch)
        })
    }
}
