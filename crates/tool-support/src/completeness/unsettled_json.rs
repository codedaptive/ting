use ::store::LayerState;

use super::unsettled_json_waiting;

pub fn unsettled_json(states: &[LayerState]) -> String {
    unsettled_json_waiting(states, 0)
}
