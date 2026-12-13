//! Build an answer from a session's history and record its completed emission.
use repo_state_worktrees::WorktreeIndexMismatch;
use serde_json::{Map, Value};
use server_core::projects::ProjectHandle;
use server_core::protocol::{SessionCall, ToolResult};
use std::cell::RefCell;
use tool_explore_controller::{explore_parts, handle_explore_with_capabilities};
use tool_explore_session::{view_for_project, ExploreSessionState};
use tool_support_arguments::required_string;
use tool_support_project::IndexedProject;

pub(super) fn handle_explore_in_session(
    project: &IndexedProject,
    args: &Map<String, Value>,
    mismatch: Option<&WorktreeIndexMismatch>,
    session: &SessionCall<'_>,
    node_listed: bool,
    files: &RefCell<Vec<String>>,
) -> ToolResult {
    // Rust's opaque slot can be poisoned or owned by another tool. Bookkeeping must not fail an
    // answer: release either guard and run untracked, preserving the unknown value and poison.
    // This fallback is a Rust slot policy, not a mutex behaviour inherited from TypeScript.
    let mut held = match session.session_state.lock() {
        Ok(held) => held,
        Err(poisoned) => {
            drop(poisoned);
            return handle_explore_with_capabilities(project, args, mismatch, node_listed, files);
        }
    };
    let Some(state) =
        held.get_or_insert_with(|| Box::new(ExploreSessionState::default())).downcast_mut::<ExploreSessionState>()
    else {
        drop(held);
        return handle_explore_with_capabilities(project, args, mismatch, node_listed, files);
    };
    // Keep the lock through recording so another call cannot build against the same old view.
    // Only the resolved project's answer is built here; dispatch and admission stay outside the lock.
    // The answer is read in one state of the index (`explore_parts`), its build tried again while a write moves the
    // index. When that read shows a stale file or the folder's revision moved from the one recorded, the root is caught
    // up once through the session's `fresh_sync` and read once more; only the emission of the read answered is
    // recorded, once, and its diagnostics written once. The files of that read's sections are noted into `files` for
    // the tokens-saved estimate.
    let view = state.view();
    let prior = view_for_project(Some(&view), &project.root().to_string_lossy());
    let query = match required_string(args, "query") {
        Ok(query) => query,
        Err(result) => return result,
    };
    let (result, emission) =
        explore_parts(project, query, args, prior.as_ref(), node_listed, session.fresh_sync, files);
    if let Some(emission) = emission {
        state.record(emission);
    }
    result
}
