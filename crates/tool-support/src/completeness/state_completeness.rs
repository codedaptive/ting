use ::store::LayerState;

use super::{state_completeness_waiting, Completeness};

pub fn state_completeness(states: &[LayerState]) -> Option<Completeness> {
    state_completeness_waiting(states, 0)
}
