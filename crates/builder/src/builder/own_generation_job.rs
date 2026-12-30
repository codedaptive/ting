use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use super::current_generation::current_generation;
use super::graph_need::GraphNeed;
use super::held_generation_identity::held_generation_identity;
use super::job_time_left::job_time_left;
use super::layer_graph_wait::layer_graph_wait;
use super::own_generation_inputs::own_generation_inputs;
use super::own_generation_opened::OwnGenerationOpened;
use super::own_generation_target::OwnGenerationTarget;
use super::own_layer_key::own_layer_key;
use super::pinned_graphs::pinned_graphs;
use super::prepare_own_generation::prepare_own_generation;
use super::recorded_required_chain::recorded_required_chain;
use super::same_shape::same_shape;
use super::service_shared::ServiceShared;
use super::sync_own_generation::sync_own_generation;
use crate::folder::index_folder;
use ::index::{now_ms, IndexOptions};
use ::repo_state::{choose_required_chain, RequiredChain, Vcs};
use ::shared::git::default_vcs;
use ::store::registry::{OwnLayerKey, StoreState};
use ::store::StoreError;
use ::watch_sync::{classify_store_error, WatchSyncError};
use ::watcher::project_index::project_scan_config_in;

pub(super) fn own_generation_job(
    shared: &ServiceShared,
    root: &Path,
    folder: Option<&str>,
    from_nothing: bool,
    cancel: Option<&AtomicBool>,
    deadline_ms: Option<u64>,
) -> Result<OwnGenerationOpened, WatchSyncError> {
    let store_error = |e: StoreError| classify_store_error(&e);
    let state_dir = shared.options.state_dir.as_path();
    let vcs = default_vcs();
    let key = own_layer_key(root, index_folder(folder).as_deref());
    adopt_after_rebuild(shared, &key).map_err(store_error)?;
    let identities = match layer_graph_wait(shared, &vcs, root, folder) {
        GraphNeed::Ready(identities) => identities,
        GraphNeed::Prepare(..) => return Ok(OwnGenerationOpened::Waiting),
        GraphNeed::Unread(message) => return Err(WatchSyncError::Failed(message)),
    };
    let (handle, registry) = shared.read_registry().map_err(store_error)?;
    let recorded = recorded_required_chain(state_dir, &registry, &vcs, root, folder);
    let target = target_of(&vcs, root, key, recorded.as_ref(), identities)?;
    let left = deadline_ms.map(|at| move || job_time_left(at, shared.options.clock.now_ms()));
    let options = IndexOptions {
        scan: folder.map(|name| project_scan_config_in(root, name)),
        time_left: left.as_ref().map(|f| f as &dyn Fn() -> Duration),
        ..IndexOptions::default()
    };
    let current = current_generation(&registry, &target.key).filter(|current| {
        !from_nothing
            && current.state == StoreState::Published
            && recorded.as_ref().is_some_and(|recorded| same_shape(recorded, &target.chain))
    });
    if let Some(current) = current.filter(|current| current.pins == target.nearest) {
        let identity = held_generation_identity(&vcs, root, &registry, &target.key, current)?;
        let options = IndexOptions { identity: Some(identity), ..options.clone() };
        let synced = sync_own_generation(state_dir, &vcs, root, &current.file, &target.pins, &options, cancel)?;
        if let Some((store, synced)) = synced {
            return Ok(OwnGenerationOpened::Opened(store, Some(synced)));
        }
    }
    let source = current.filter(|current| current.pins != target.nearest);
    let pins = pinned_graphs(&registry, &target.nearest).map_err(store_error)?;
    let inputs = own_generation_inputs(&vcs, root)?;
    prepare_own_generation(
        shared,
        &handle,
        &vcs,
        root,
        folder,
        &registry,
        &target,
        from_nothing,
        source,
        inputs,
        &pins,
        &options,
        cancel,
    )
}

fn adopt_after_rebuild(shared: &ServiceShared, key: &OwnLayerKey) -> Result<(), StoreError> {
    let (handle, registry) = shared.read_registry()?;
    if registry.rebuilt_at.is_some() && !registry.own_layers.iter().any(|layer| layer.key == *key) {
        handle.adopt_own_layer(key, now_ms())?;
    }
    Ok(())
}

fn target_of(
    vcs: &dyn Vcs,
    root: &Path,
    key: OwnLayerKey,
    recorded: Option<&RequiredChain>,
    identities: Vec<String>,
) -> Result<OwnGenerationTarget, WatchSyncError> {
    let failed = |what: String| WatchSyncError::Failed(format!("could not read the chain of {}: {what}", root.display()));
    let chain = choose_required_chain(vcs, root, recorded).map_err(|e| failed(e.to_string()))?;
    let branches: Option<Vec<String>> = match &chain {
        RequiredChain::Layers { steps, .. } => steps.iter().map(|step| step.branch.clone()).collect(),
        RequiredChain::Flat | RequiredChain::OwnLayer => None,
    };
    let branches = branches.ok_or_else(|| failed("a step names no branch".into()))?;
    if branches.is_empty() || branches.len() != identities.len() {
        return Err(failed(format!("{} graphs for {} steps", identities.len(), branches.len())));
    }
    let nearest = identities.iter().rev().cloned().collect();
    Ok(OwnGenerationTarget { key, chain, pins: identities.into_iter().zip(branches).collect(), nearest })
}
