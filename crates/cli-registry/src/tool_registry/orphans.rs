//! Bind orphan queries to the open graph, project sources and indexed text search.
use super::ProjectTool;
use ccvcslib::Revision;
use repo_state_worktrees::WorktreeIndexMismatch;
use serde_json::{Map, Value};
use store_tails::reference_name_tail;
use tool_orphans_io::{search_project, OrphansIoOver, ProjectIo};
use tool_orphans_model::{OrphansIo, OrphansStore};
use tool_orphans_store::orphans_store_over;
use tool_protocol::{FreshSync, ProjectHandle, SessionCall, Tool, ToolCall, ToolResult};
use tool_support_checkpoint::with_answer_checkpoint_properties;

/// Read a diff with the program's VCS and open its pre-images only after selecting the merge base.
pub fn handle_orphans(
    project: &dyn ProjectHandle,
    args: &Map<String, Value>,
    _: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    let vcs = shared_git::default_vcs();
    let store = orphans_store_over(project.graph(), reference_name_tail);
    let search = |pattern: &str, cap| search_project(project, pattern, cap);
    let io = |base: &Revision| -> Box<dyn OrphansIo + '_> {
        Box::new(OrphansIoOver {
            vcs: &vcs, sources: project.sources(), root: project.root(), merge_base: base.clone(), search: &search,
        })
    };
    tool_orphans_handler::handle_orphans(project, args, &vcs, &store, &io)
}

/// A query that reads the current tree without a merge base.
pub type Query = fn(
    &dyn ProjectHandle, &Map<String, Value>, Option<&dyn FreshSync>, &dyn OrphansStore, &dyn OrphansIo,
) -> ToolResult;

/// Give a query the graph and files of the admitted project and the session's optional sync handle.
pub fn answer(
    query: Query,
    project: &dyn ProjectHandle,
    args: &Map<String, Value>,
    sync: Option<&dyn FreshSync>,
) -> ToolResult {
    let store = orphans_store_over(project.graph(), reference_name_tail);
    let search = |pattern: &str, cap| search_project(project, pattern, cap);
    let io = ProjectIo { sources: project.sources(), root: project.root(), search: &search };
    query(project, args, sync, &store, &io)
}

pub(super) struct QueryTool {
    pub(super) project: ProjectTool,
    pub(super) query: Query,
}

impl Tool for QueryTool {
    fn name(&self) -> &str {
        self.project.name
    }

    fn definition(&self) -> Value {
        with_answer_checkpoint_properties((self.project.definition)())
    }

    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        self.project.call_with_answer(call, false, self.project.answer)
    }

    fn call_in_session(&self, call: &ToolCall, session: &SessionCall<'_>) -> Result<ToolResult, String> {
        self.project.call_with_session_answer(call, session, |project, args, _| {
            answer(self.query, project, args, session.fresh_sync)
        })
    }
}
