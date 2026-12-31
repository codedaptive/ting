use ::store::LayerState;

use super::{unsettled_completeness, Completeness};



pub fn unsettled_state_completeness(states: &[LayerState], waiting: usize) -> Completeness {
    let mut judged = unsettled_completeness();
    judged.add_state_waiting(states, &[], waiting);
    judged
}
