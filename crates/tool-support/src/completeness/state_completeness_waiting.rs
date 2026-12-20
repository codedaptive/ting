use ::store::{IndexCompletion, LayerState};

use super::Completeness;

pub fn state_completeness_waiting(states: &[LayerState], waiting: usize) -> Option<Completeness> {
    if states
        .iter()
        .all(|state| state.completion == IndexCompletion::Complete)
    {
        return None;
    }
    let mut judged = Completeness::default();
    judged.add_state_waiting(states, &[], waiting);
    Some(judged)
}
