use std::path::Path;

use super::chain_branches::chain_branches;
use super::current_generation::current_generation;
use super::layer_open_mode::LayerOpenMode;
use super::own_layer_key::own_layer_key;
use crate::folder::index_folder as data_folder;
use ::repo_state::Vcs;
use ::store::registry::{RegistryState, StoreState};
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
}
