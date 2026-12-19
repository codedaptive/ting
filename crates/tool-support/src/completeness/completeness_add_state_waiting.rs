use ::store::{IndexCompletion, LayerState};

use super::{incomplete_index_detail, reason_details, Completeness, CompletenessReason, ReasonKind};

impl Completeness {
    pub fn add_state_waiting(&mut self, states: &[LayerState], stale: &[String], waiting: usize) {
        if states.iter().any(|state| state.completion != IndexCompletion::Complete) {
            self.add(Some(CompletenessReason {
                kind: ReasonKind::IncompleteIndex,
                detail: incomplete_index_detail(waiting),
            }));
        }
        let names: Vec<&str> = stale.iter().map(String::as_str).collect();
        self.add(reason_details(ReasonKind::Stale, names.len(), &names));
    }
}
