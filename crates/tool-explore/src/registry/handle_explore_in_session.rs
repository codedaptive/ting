use crate::explore::session::{view_for_project, ExploreSessionState};
use crate::handlers::explore::{explore_parts, handle_explore_with_capabilities};
use ::repo_state::WorktreeIndexMismatch;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::{SessionCall, ToolResult};
use ::tool_support::checkpoint::BudgetedSync;
use ::tool_support::handlers::required_string;
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};
use std::cell::RefCell;

pub(super) fn handle_explore_in_session(
    project: &IndexedProject,
    args: &Map<String, Value>,
    mismatch: Option<&WorktreeIndexMismatch>,
    session: &SessionCall<'_>,
    node_listed: bool,
    fresh_sync: Option<BudgetedSync<'_>>,
    files: &RefCell<Vec<String>>,
) -> ToolResult {
    let Some(view) = with_explore_state(session, |state| state.view()) else {
        return handle_explore_with_capabilities(project, args, mismatch, node_listed, files);
    };
    let query = match required_string(args, "query") {
        Ok(query) => query,
        Err(result) => return result,
    };
    let prior = view_for_project(Some(&view), &project.root().to_string_lossy());
    let (result, emission) = explore_parts(
        project,
        query,
        args,
        prior.as_ref(),
        node_listed,
        fresh_sync,
        files,
    );
    if let Some(emission) = emission {
        with_explore_state(session, |state| {
            state.record(emission);
        });
    }
    result
}

fn with_explore_state<T>(
    session: &SessionCall<'_>,
    action: impl FnOnce(&mut ExploreSessionState) -> T,
) -> Option<T> {
    let mut held = session.session_state.lock().ok()?;
    held.get_or_insert_with(|| Box::new(ExploreSessionState::default()))
        .downcast_mut::<ExploreSessionState>()
        .map(action)
}
