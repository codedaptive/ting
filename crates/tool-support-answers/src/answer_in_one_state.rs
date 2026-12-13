//! `answer_in_one_state`: a tool's text answer read wholly within one state of the index.
//! No sibling test: it reads a real store. `zit_index_state_unsettled_has_no_rows` and the callers rows of
//! crates/tessera/tests/tools/tool_index_state.rs prove it.

use ::server_core::protocol::ToolResult;

use crate::one_state_answer::OneStateAnswer;
use crate::one_state_text::one_state_text;
use crate::read_one_state::read_one_state;
use tool_support_project::IndexedProject;

/// Reads `read` in one state of `project`'s index with its stale used files (`read_one_state`) and answers it with
/// `one_state_text`. A layer not caught up over its base's new revision answers the catch-up guidance
/// (`stale_layer_answer`) with no completeness line; a store error is the `tool_failure` `read_one_state` gives.
pub fn answer_in_one_state(
    project: &IndexedProject,
    read: impl FnMut(&IndexedProject) -> OneStateAnswer,
) -> ToolResult {
    match read_one_state(project, false, read) {
        Ok((outcome, stale)) => one_state_text(outcome, &stale),
        Err(failure) => failure,
    }
}
