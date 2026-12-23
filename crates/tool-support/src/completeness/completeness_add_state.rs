use ::store::LayerState;

use super::Completeness;

impl Completeness {
    pub fn add_state(&mut self, states: &[LayerState], stale: &[String]) {
        self.add_state_waiting(states, stale, 0);
    }
}
