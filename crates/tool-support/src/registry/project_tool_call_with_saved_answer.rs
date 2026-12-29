use std::cell::RefCell;
use std::path::PathBuf;

use super::project_tool::ProjectTool;
use crate::checkpoint::BudgetedSync;
use crate::project::IndexedProject;
use crate::tokens_saved::with_tokens_saved;
use ::repo_state::WorktreeIndexMismatch;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::{SessionCall, ToolCall, ToolResult};
use serde_json::{Map, Value};

impl ProjectTool {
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
            Option<BudgetedSync<'_>>,
        ) -> ToolResult,
    ) -> Result<ToolResult, String> {
        let files = RefCell::new(Vec::new());
        let root: RefCell<Option<PathBuf>> = RefCell::default();
        let result =
            self.call_with_budgeted_answer(call, session, |project, args, mismatch, fresh| {
                let project_root = ProjectHandle::root(project).to_path_buf();
                let mut result = answer(project, args, mismatch, &files, fresh);
                if json {
                    result = with_tokens_saved(
                        result,
                        &project_root,
                        &files.borrow(),
                        self.name,
                        true,
                        session.savings,
                    );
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
