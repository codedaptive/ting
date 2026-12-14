//! `ProjectTool::call_with_saved_answer`: the session path with the answer's tokens-saved estimate.

use std::cell::RefCell;
use std::sync::Arc;

use crate::project_tool::ProjectTool;
use graph_data::WorktreeIndexMismatch;
use serde_json::{Map, Value};
use tool_protocol::ProjectHandle;
use tool_protocol::{SessionCall, ToolCall, ToolResult};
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
            &dyn ProjectHandle,
            &Map<String, Value>,
            Option<&WorktreeIndexMismatch>,
            &RefCell<Vec<String>>,
        ) -> ToolResult,
    ) -> Result<ToolResult, String> {
        let files = RefCell::new(Vec::new());
        let opened: RefCell<Option<Arc<dyn ProjectHandle>>> = RefCell::default();
        let result = self.answer_call(
            call, session.has_builder, session.fresh_sync, session.cli_index_root, session.cli_folder,
            |handle, args, mismatch| {
                let project = handle.as_ref();
                let mut result = answer(project, args, mismatch, &files);
                if json {
                    result = with_tokens_saved(
                        result, Some(project.sources()), project.root(), &files.borrow(), self.name, true, session.savings,
                    );
                }
                opened.replace(Some(handle.clone()));
                result
            },
        )?;
        match opened.into_inner() {
            Some(_) if json => Ok(result),
            project => Ok(with_tokens_saved(
                result,
                project.as_ref().map(|p| p.sources() as &dyn source_api::SourceRead),
                project.as_ref().map_or(&call.project_path, |p| p.root()),
                &files.borrow(),
                self.name,
                json,
                session.savings,
            )),
        }
    }
}
