//! `handle_status_result`: the status facts as a one-state answer, success or failure.

use repo_state_worktrees::WorktreeIndexMismatch;
use ::tool_support::handlers::tool_failure::tool_failure;
use ::tool_support::handlers::OneStateAnswer;

use super::render_status::render_status;
use tool_status_facts::StatusFacts;

/// Keep runtime status and injected measurements on the same rendering and store-error path: read facts are
/// `render_status`'s text with no tail, completeness of its own or used files (status names no files, so nothing is stale), and a
/// failed store read is the fork's `tool_failure`.
pub(super) fn handle_status_result(
    facts: Result<StatusFacts, String>,
    mismatch: Option<&WorktreeIndexMismatch>,
) -> OneStateAnswer {
    match facts {
        Ok(facts) => OneStateAnswer::Answer {
            body: render_status(&facts, mismatch),
            tail: String::new(),
            completeness: None,
            used: Vec::new(),
        },
        Err(err) => OneStateAnswer::Failed(tool_failure(&err)),
    }
}
