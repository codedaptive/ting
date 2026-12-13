//! `answer_json_in_one_state`: a tool's JSON answer read wholly within one state of the index.
//! No sibling test: it reads a real store. `zit_index_state_json_answers` and `zit_index_state_blast_answers`
//! (crates/tessera/tests/tools/tool_index_state_all.rs) prove it.

use ::server_core::protocol::ToolResult;

use crate::one_state_answer::OneStateAnswer;
use crate::one_state_json::one_state_json;
use crate::read_one_state::read_one_state;
use tool_support_project::IndexedProject;

/// Reads `read` in one state of `project`'s index with its stale used files (`read_one_state`) and answers it with
/// `one_state_json`. A layer not caught up over its base's new revision answers the catch-up guidance object
/// (`stale_layer_answer`) with no `completeness` key; a store error is the `tool_failure` `read_one_state` gives.
pub fn answer_json_in_one_state(
    project: &IndexedProject,
    read: impl FnMut(&IndexedProject) -> OneStateAnswer,
) -> ToolResult {
    match read_one_state(project, false, read) {
        Ok((outcome, stale)) => one_state_json(outcome, &stale),
        Err(failure) => failure,
    }
}
