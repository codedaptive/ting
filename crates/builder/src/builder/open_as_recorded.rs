use std::path::Path;

use super::layer_open_mode::LayerOpenMode;
use ::index::overlay::REQUIRED_CHAIN_KEY;
use ::repo_state::RequiredChain;
use ::store::registry::{GenerationRecord, RegistryState};
use ::store::{LayeredStore, StoreError};

impl LayerOpenMode {
    pub(super) fn open_as_recorded(
        self,
        state_dir: &Path,
        registry: &RegistryState,
        current: &GenerationRecord,
        mut used: Vec<String>,
        on_chain_open: &dyn Fn(),
    ) -> Result<(LayeredStore, Vec<String>), StoreError> {
        used.resize(current.pins.len(), String::new());
        if matches!(self, Self::Status) {
            for (identity, branch) in current.pins.iter().rev().zip(&mut used) {
                let Some(graph) = registry.graphs.iter().find(|graph| graph.identity.as_ref() == Some(identity)) else {
                    continue;
                };
                match graph.branches.as_slice() {
                    [only] => branch.clone_from(only),
                    aliases if !aliases.contains(branch) => branch.clear(),
                    _ => {}
                }
            }
        }
        let view = self.open_over(state_dir, current, &used, on_chain_open)?;
        let recorded = recorded_branches(current, view.own_metadata(REQUIRED_CHAIN_KEY)?.as_deref())?;
        if matches!(self, Self::Waiting) && recorded != used {
            return Ok((self.open_over(state_dir, current, &recorded, on_chain_open)?, recorded));
        }
        Ok((view, recorded))
    }
}

fn recorded_branches(current: &GenerationRecord, record: Option<&str>) -> Result<Vec<String>, StoreError> {
    let branches: Option<Vec<String>> = match record.and_then(RequiredChain::from_record) {
        Some(RequiredChain::Layers { steps, .. }) => steps.into_iter().map(|step| step.branch).collect(),
        _ => None,
    };
    branches.filter(|branches| branches.len() == current.pins.len()).ok_or_else(|| StoreError::Unreadable {
        path: current.file.clone(),
        reason: format!("its required chain does not name a branch for each of its {} pins", current.pins.len()),
    })
}
