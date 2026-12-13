//! `handle_status`: answer `status`.

use serde_json::{Map, Value};

use repo_state_worktrees::WorktreeIndexMismatch;
use ::server_core::protocol::ToolResult;
use ::tool_support::handlers::answer_in_one_state;
use ::tool_support::project::IndexedProject;

use super::handle_status_result::handle_status_result;
use tool_status_facts::read_status_facts;

/// The status of `project` (`read_status_facts`, `render_status`), with the verbose worktree warning when the index
/// belongs to another working tree (`mismatch`), read in one state of the index (`answer_in_one_state`;
/// SPEC-codegraph-server rules 53 and 54): the text is followed by a blank line and the `Index:` lines of that state.
/// The tool takes no arguments but `projectPath`, so `_args` is unread. A failed store read is the fork's tool
/// failure, with no `Index:` line.
pub fn handle_status(
    project: &IndexedProject,
    _args: &Map<String, Value>,
    mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    answer_in_one_state(project, |p| handle_status_result(read_status_facts(p), mismatch))
}
