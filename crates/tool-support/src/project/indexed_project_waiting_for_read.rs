use ::store::StateRead;

use super::IndexedProject;

impl IndexedProject {
    pub fn waiting_for_read<T>(&self, outcome: &StateRead<T>) -> usize {
        match outcome {
            StateRead::Read { states, .. } | StateRead::Unsettled { states } => self.waiting_references(states),
        }
    }
}
