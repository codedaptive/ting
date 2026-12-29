use std::path::Path;

use super::chain_branches::chain_branches;
use super::current_generation::current_generation;
use super::layer_open_mode::LayerOpenMode;
use super::own_layer_key::own_layer_key;
use crate::folder::index_folder as data_folder;
use ::index::overlay::REQUIRED_CHAIN_KEY;
use ::repo_state::{RequiredChain, Vcs};
use ::store::registry::{GenerationRecord, RegistryState, StoreState};
use ::store::{LayeredStore, StoreError};

pub(super) fn open_own_view_pinned(
    state_dir: &Path,
    registry: &RegistryState,
    vcs: &dyn Vcs,
    root: &Path,
    index_folder: Option<&str>,
) -> Option<Result<(LayeredStore, (String, String)), StoreError>> {
    LayerOpenMode::Waiting.open_own_view_pinned(state_dir, registry, vcs, root, index_folder)
}

impl LayerOpenMode {
    pub(super) fn open_own_view_pinned(
        self,
        state_dir: &Path,
        registry: &RegistryState,
        vcs: &dyn Vcs,
        root: &Path,
        index_folder: Option<&str>,
    ) -> Option<Result<(LayeredStore, (String, String)), StoreError>> {
        let branches = || chain_branches(vcs, root).unwrap_or_default();
        self.open_current_generation(state_dir, registry, root, index_folder, branches, &|| ())
    }

    pub(super) fn open_current_generation(
        self,
        state_dir: &Path,
        registry: &RegistryState,
        root: &Path,
        index_folder: Option<&str>,
        lineage: impl FnOnce() -> Vec<String>,
        on_chain_open: &dyn Fn(),
    ) -> Option<Result<(LayeredStore, (String, String)), StoreError>> {
        let key = own_layer_key(root, data_folder(index_folder).as_deref());
        let current =
            current_generation(registry, &key).filter(|generation| generation.state == StoreState::Published)?;
        let opened = self.open_as_recorded(state_dir, registry, current, lineage(), on_chain_open);
        Some(opened.and_then(|(view, branches)| {
            let root_pin = current.pins.last().cloned().zip(branches.into_iter().next());
            Ok((view, root_pin.ok_or_else(|| StoreError::NotInRegistry { what: "pins".into() })?))
        }))
    }

    fn open_as_recorded(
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

    fn open_over(
        self,
        state_dir: &Path,
        current: &GenerationRecord,
        branches: &[String],
        on_chain_open: &dyn Fn(),
    ) -> Result<LayeredStore, StoreError> {
        let pins: Vec<(String, String)> = current.pins.iter().rev().cloned().zip(branches.iter().cloned()).collect();
        let below = self.open_pinned_chain(state_dir, &pins, on_chain_open)?;
        match self {
            Self::Waiting => LayeredStore::open_reader(&current.file, below),
            Self::Status => LayeredStore::open_status_reader(&current.file, below),
        }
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
