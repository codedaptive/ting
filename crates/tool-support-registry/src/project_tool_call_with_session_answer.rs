//! `ProjectTool::call_with_session_answer`: the shared project path with a session's trusted context.
use crate::project_tool::ProjectTool;
use repo_state_worktrees::WorktreeIndexMismatch;
use serde_json::{Map, Value};
use server_core::protocol::{SessionCall, ToolCall, ToolResult};
use tool_support_project::IndexedProject;

impl ProjectTool {
    /// `answer_call` with the session's builder presence and its fresh-sync handle, so a `fresh: true`
    /// wait syncs the project root through the session's builder when it has one. It also carries the
    /// session's CLI-chosen root (`cli_index_root`), which the answer uses in place of its own selection, and the
    /// CLI's data folder (`cli_folder`), which the root is opened in on a CLI call.
    pub fn call_with_session_answer(
        &self,
        call: &ToolCall,
        session: &SessionCall<'_>,
        answer: impl FnOnce(&IndexedProject, &Map<String, Value>, Option<&WorktreeIndexMismatch>) -> ToolResult,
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
