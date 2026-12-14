//! `state_completeness`: the completeness an answer with none of its own gives from the state it was read from.

use ::graph_api::{IndexCompletion, LayerState};

use tool_support_completeness::Completeness;

/// The completeness of an answer rule 45 does not name (SPEC-codegraph-server rule 56): `Some` holding the
/// `incomplete-index` reason alone when a layer of `states` is not `Complete`, `None` when every layer is (or there
/// are none), so an answer from a complete index prints no completeness and never `Complete.`.
pub fn state_completeness(states: &[LayerState]) -> Option<Completeness> {
    if states.iter().all(|state| state.completion == IndexCompletion::Complete) {
        return None;
    }
    let mut judged = Completeness::default();
    judged.add_state(states, &[]);
    Some(judged)
}
