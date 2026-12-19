use ::store::{IndexCompletion, LayerState};

use super::IndexedProject;

impl IndexedProject {
    pub fn waiting_references(&self, states: &[LayerState]) -> usize {
        if states.iter().all(|state| state.completion == IndexCompletion::Complete) {
            return 0;
        }
        ::store::CountReads::pending_references_count(self.graph().store()).unwrap_or_default()
    }
}
