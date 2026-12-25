use std::path::Path;

use super::chain_branches::chain_branches;
use super::current_generation::current_generation;
use super::open_pinned_chain::open_pinned_chain;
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
    let key = own_layer_key(root, data_folder(index_folder).as_deref());
    let current =
        current_generation(registry, &key).filter(|generation| generation.state == StoreState::Published)?;
    let lineage = chain_branches(vcs, root).unwrap_or_default();
    Some(open_as_recorded(state_dir, current, lineage).and_then(|(view, branches)| {
        let root_pin = current.pins.last().cloned().zip(branches.into_iter().next());
        Ok((view, root_pin.ok_or_else(|| StoreError::NotInRegistry { what: "pins".into() })?))
    }))
}

fn open_as_recorded(
    state_dir: &Path,
    current: &GenerationRecord,
    lineage: Vec<String>,
) -> Result<(LayeredStore, Vec<String>), StoreError> {
    let mut used = lineage;
    used.resize(current.pins.len(), String::new());
    let view = open_over(state_dir, current, &used)?;
    let recorded = recorded_branches(current, view.own_metadata(REQUIRED_CHAIN_KEY)?.as_deref())?;
    if recorded == used {
        return Ok((view, used));
    }
    Ok((open_over(state_dir, current, &recorded)?, recorded))
}

fn open_over(state_dir: &Path, current: &GenerationRecord, branches: &[String]) -> Result<LayeredStore, StoreError> {
    let pins: Vec<(String, String)> = current.pins.iter().rev().cloned().zip(branches.iter().cloned()).collect();
    LayeredStore::open_reader(&current.file, open_pinned_chain(state_dir, &pins)?)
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
