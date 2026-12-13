//! `ProjectTool::call_with_saved_answer`: the session path with the answer's tokens-saved estimate.
//! No sibling test: it answers from a real index. The tests of crates/tessera/tests/tools/tool_tokens_saved_*.rs
//! prove it.

use std::cell::RefCell;
use std::path::PathBuf;

use crate::project_tool::ProjectTool;
use repo_state_worktrees::WorktreeIndexMismatch;
use serde_json::{Map, Value};
use server_core::projects::ProjectHandle;
use server_core::protocol::{SessionCall, ToolCall, ToolResult};
use tool_support_project::IndexedProject;
use tool_support_savings::with_tokens_saved;

impl ProjectTool {
    /// `call_with_session_answer` for an answer that replaces reading (server spec rules 24-28): `answer` also gets a
    /// list to note the files that hold its symbols into, in its rank order, and the result carries its tokens-saved
    /// estimate (`with_tokens_saved`, verb `name`, from the session's `savings`), recorded once per answer. A `json`
    /// answer gets `saved` inside the answer step, on the handler's own result, so the Checkpoint footer, worktree
    /// notice and partial-index sign added after it leave the JSON object whole. A text answer gets its line after
    /// those, so the line is the answer's first. The folder recorded is the opened project's root, or the call's
    /// project path for an answer given before a project opened (a refusal or the not-indexed guidance), which notes
    /// no files. An `Err` (no answer) records nothing.
    pub fn call_with_saved_answer(
        &self,
        call: &ToolCall,
        session: &SessionCall<'_>,
        json: bool,
        answer: impl FnOnce(
            &IndexedProject,
            &Map<String, Value>,
            Option<&WorktreeIndexMismatch>,
            &RefCell<Vec<String>>,
        ) -> ToolResult,
    ) -> Result<ToolResult, String> {
        let files = RefCell::new(Vec::new());
        let root: RefCell<Option<PathBuf>> = RefCell::default();
        let result = self.call_with_session_answer(call, session, |project, args, mismatch| {
            let project_root = ProjectHandle::root(project).to_path_buf();
            let mut result = answer(project, args, mismatch, &files);
            if json {
                result =
                    with_tokens_saved(result, &project_root, &files.borrow(), self.name, true, session.savings);
            }
            root.replace(Some(project_root));
            result
        })?;
        match root.into_inner() {
            Some(_) if json => Ok(result),
            root => Ok(with_tokens_saved(
                result,
                &root.unwrap_or_else(|| call.project_path.clone()),
                &files.borrow(),
                self.name,
                json,
                session.savings,
            )),
        }
    }
}
