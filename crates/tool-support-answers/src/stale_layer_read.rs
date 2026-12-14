//! `stale_layer_read`: the outcome of a read over an index layer not yet caught up over its base's new revision.
//! No sibling test: it needs a real overlay whose base has moved. The test `zit_stale_pin_answers_guidance`
//! (crates/tessera/tests/tools/tool_support_open_indexed_project_over.rs) proves it.

use tool_protocol::ProjectHandle;
use store_types::StateRead;

use crate::one_state_answer::OneStateAnswer;
use crate::stale_layer_answer::stale_layer_answer;

/// The answer every tool-support one-state read (`read_one_state`), explore and orphans give when an overlay layer of
/// `project` is not caught up over its base's new revision (`graph_api::stale_layer_states`; SPEC-codegraph-server
/// rule 11): `stale_layer_answer`'s guidance naming the layer that is behind, with the stack's states, completeness
/// only when `judged`. `None` when every layer is caught up, so the caller answers from its own read.
pub fn stale_layer_read(project: &dyn ProjectHandle, judged: bool) -> Option<StateRead<OneStateAnswer>> {
    graph_api::stale_layer_states(project.graph()).map(|(behind, states)| stale_layer_answer(&behind, states, judged))
}
