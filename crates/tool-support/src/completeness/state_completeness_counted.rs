use ::store::LayerState;

use super::Completeness;

pub fn state_completeness_counted(states: &[LayerState], pending: usize) -> Option<Completeness> {
    let mut judged = Completeness::default();
    judged.add_state_counted(states, &[], pending);
    (!judged.reasons.is_empty()).then_some(judged)
}
