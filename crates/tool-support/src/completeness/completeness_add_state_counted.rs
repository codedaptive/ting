use ::store::{IndexCompletion, LayerState};

use super::{incomplete_index_reason, Completeness};

impl Completeness {
    pub fn add_state_counted(&mut self, states: &[LayerState], stale: &[String], pending: usize) {
        let unfinished = states.iter().filter(|state| state.completion != IndexCompletion::Complete).count();
        self.add(incomplete_index_reason(unfinished, pending));
        self.add_state(&[], stale);
    }
}
