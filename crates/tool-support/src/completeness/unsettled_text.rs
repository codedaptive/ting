use ::store::LayerState;

use super::unsettled_text_waiting;

pub fn unsettled_text(states: &[LayerState]) -> String {
    unsettled_text_waiting(states, 0)
}
