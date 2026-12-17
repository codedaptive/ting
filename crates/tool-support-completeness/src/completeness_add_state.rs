//! `Completeness::add_state`.

use ::graph_data::{IndexCompletion, LayerState};

use crate::{reason_details, Completeness, ReasonKind};

impl Completeness {
    /// Adds the reasons the state an answer was read from gives (SPEC-codegraph-server rules 46, 53 and 56):
    /// `incomplete-index` when any layer of `states` shows its last job unfinished (`Incomplete`) or not recorded
    /// (`Unrecorded`), counting such layers; `stale` naming the files in `stale`, the used files whose disk copy fails rule 33's
    /// hash test, in the order given. Neither is added when it does not apply.
    pub fn add_state(&mut self, states: &[LayerState], stale: &[String]) {
        let unfinished = states.iter().filter(|state| state.completion != IndexCompletion::Complete).count();
        self.add(reason_details(ReasonKind::IncompleteIndex, unfinished, &[]));
        let names: Vec<&str> = stale.iter().map(String::as_str).collect();
        self.add(reason_details(ReasonKind::Stale, names.len(), &names));
    }
}
