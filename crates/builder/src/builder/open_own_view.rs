use std::path::Path;

use super::chain_branches::chain_branches;
use super::open_pinned_chain::open_pinned_chain;
use super::own_layer_key::own_layer_key;
use ::repo_state::Vcs;
use ::store::registry::RegistryState;
use ::store::{LayeredStore, StoreError};

pub(super) fn open_own_view(
    state_dir: &Path,
    registry: &RegistryState,
    vcs: &dyn Vcs,
    root: &Path,
    index_folder: Option<&str>,
) -> Option<Result<LayeredStore, StoreError>> {
    let key = own_layer_key(root, index_folder);
    let layer = registry.own_layers.iter().find(|layer| layer.key == key)?;
    let number = layer.current_generation?;
    let current = layer.generations.iter().find(|generation| generation.generation == number)?;
    let Some(branches) = chain_branches(vcs, root).filter(|branches| branches.len() == current.pins.len()) else {
        return Some(Err(StoreError::NotInRegistry { what: format!("branches of the pins of {}", key.folder) }));
    };
    let pins: Vec<(String, String)> = current.pins.iter().rev().cloned().zip(branches).collect();
    Some(open_pinned_chain(state_dir, &pins).and_then(|chain| LayeredStore::open_reader(&current.file, chain)))
}
