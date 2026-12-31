use ::store::LayerState;

use super::{completeness_line, index_state_line, unsettled_state_completeness};

pub fn unsettled_text_waiting(states: &[LayerState], waiting: usize) -> String {
    format!(
        "{}\n{}",
        completeness_line(&unsettled_state_completeness(states, waiting)),
        index_state_line(states)
    )
}
