//! `answer_json_judged_in_one_state`: the JSON answer, read wholly within one state of the index, of a tool whose
//! answer says whether it is complete.
//! No sibling test: it reads a real store. The test `zit_stale_pin_answers_guidance`
//! (crates/tessera/tests/tools/tool_support_open_indexed_project_over.rs) proves it.

use ::server_core::protocol::ToolResult;

use crate::one_state_answer::OneStateAnswer;
use crate::one_state_json::one_state_json;
use crate::read_one_state::read_one_state;
use tool_support_project::IndexedProject;

/// `answer_json_in_one_state` for the answers SPEC-codegraph-server rule 45 names (callers, impact, orphans and the
/// like): `read` in one state of `project`'s index with its stale used files (`read_one_state`), answered with
/// `one_state_json`. A layer not caught up over its base's new revision answers the catch-up guidance object
/// (`stale_layer_answer`) with its `not-run` completeness (rule 46); a store error is the `tool_failure`
/// `read_one_state` gives.
pub fn answer_json_judged_in_one_state(
    project: &IndexedProject,
    read: impl FnMut(&IndexedProject) -> OneStateAnswer,
) -> ToolResult {
    match read_one_state(project, true, read) {
        Ok((outcome, stale)) => one_state_json(outcome, &stale),
        Err(failure) => failure,
    }
}
