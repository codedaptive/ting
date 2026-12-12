use ::store::LayerState;

use super::{unsettled_completeness, Completeness};

pub fn unsettled_state_completeness_counted(states: &[LayerState], pending: usize) -> Completeness {
    let mut judged = unsettled_completeness();
    judged.add_state_counted(states, &[], pending);
    judged
}
