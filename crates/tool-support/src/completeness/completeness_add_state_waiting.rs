use ::store::{IndexCompletion, LayerState};

use super::{incomplete_index_detail, layer_folder, reason_details, Completeness, CompletenessReason, ReasonKind};

impl Completeness {
    pub fn add_state_waiting(&mut self, states: &[LayerState], stale: &[String], waiting: usize) {
        let folders: Vec<_> = states
            .iter()
            .filter(|state| state.completion != IndexCompletion::Complete)
            .map(|state| layer_folder(state.layer.path()).to_string_lossy())
            .collect();
        if !folders.is_empty() {
            let names: Vec<&str> = folders.iter().map(|folder| folder.as_ref()).collect();
            self.add(Some(CompletenessReason {
                kind: ReasonKind::IncompleteIndex,
                detail: incomplete_index_detail(waiting, &names),
            }));
        }
        let names: Vec<&str> = stale.iter().map(String::as_str).collect();
        self.add(reason_details(ReasonKind::Stale, names.len(), &names));
    }
}
