//! `handle_files`: answer `files`.

use serde_json::{Map, Value};

use repo_state_worktrees::WorktreeIndexMismatch;
use ::server_core::protocol::ToolResult;
use ::tool_support::handlers::answer_in_one_state;
use ::tool_support::project::IndexedProject;

use super::files_parts::files_parts;
use super::read_files_args::read_files_args;

/// The fork's `handleFiles`, read in one state of the index (`answer_in_one_state`; SPEC-codegraph-server rules 53
/// and 54): `files_parts`'s listing or its sentence, then a blank line and the `Index:` lines of the state read. The
/// listing is cut at the fork's cap (`truncate_output`) and that end follows the cut. A failed store read, other than for a stale layer
/// (`stale_layer_answer`'s guidance), is the fork's tool failure, with no `Index:` line. The worktree notice of a borrowed index is the caller's to add (`_mismatch` is
/// unread).
pub fn handle_files(
    project: &IndexedProject,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    let args = read_files_args(args);
    answer_in_one_state(project, |p| files_parts(p, &args))
}
