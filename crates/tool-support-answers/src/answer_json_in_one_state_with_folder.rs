//! `answer_json_in_one_state_with_folder`: a tool's JSON answer read wholly within one state of the index, naming the
//! folder's own revision when it has moved.
//! No sibling test: it reads a real store and runs the real `Vcs`. The symbol rows of
//! `crates/tessera/tests/tools/tool_source_branch_switch.rs` prove it.

use ::server_core::protocol::ToolResult;

use crate::one_state_answer::OneStateAnswer;
use crate::one_state_json_with_folder::one_state_json_with_folder;
use crate::read_one_state_moved::read_one_state_moved;
use tool_support_project::IndexedProject;

/// Reads `read` once in one state of `project`'s index with its stale files and the folder's revision move
/// (`read_one_state_moved`; no catch-up: a caller catches up before it asks) and answers it with
/// `one_state_json_with_folder` (SPEC-codegraph-server rules 53-55). A layer not caught up over its base's new
/// revision answers the catch-up guidance object (`stale_layer_answer`) with no `completeness` key; a store error is
/// a `tool_failure`.
pub fn answer_json_in_one_state_with_folder(
    project: &IndexedProject,
    read: impl FnMut(&IndexedProject) -> OneStateAnswer,
) -> ToolResult {
    match read_one_state_moved(project, false, read) {
        Ok((outcome, stale, moved)) => one_state_json_with_folder(outcome, &stale, moved.as_ref()),
        Err(failure) => failure,
    }
}
