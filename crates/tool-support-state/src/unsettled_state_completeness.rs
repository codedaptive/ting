//! `unsettled_state_completeness`: the judgement of an answer whose every read saw the index change, with the reason
//! the last states seen give.

use ::graph_api::LayerState;

use crate::unsettled_completeness;
use tool_support_completeness::Completeness;

/// `unsettled_completeness`'s `cut-short` reason (SPEC-ting-server rule 46), then `add_state`'s `incomplete-index`
/// reason when a layer of `states` (the last states seen) is not `Complete` (rule 56), as an answer that did read
/// gets it; on a complete index, or with no states, the `cut-short` reason alone.
pub fn unsettled_state_completeness(states: &[LayerState]) -> Completeness {
    let mut judged = unsettled_completeness();
    judged.add_state(states, &[]);
    judged
}
