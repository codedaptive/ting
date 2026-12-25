use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use super::build_own_generation::build_own_generation;
use super::end_graph_job::end_graph_job;
use super::graph_need::GraphNeed;
use super::job_time_left::job_time_left;
use super::layer_graph_wait::layer_graph_wait;
use super::own_generation_inputs::own_generation_inputs;
use super::own_generation_opened::OwnGenerationOpened;
use super::own_generation_record::own_generation_record;
use super::own_generation_target::OwnGenerationTarget;
use super::own_layer_key::own_layer_key;
use super::publish_own_generation::publish_own_generation;
use super::recorded_required_chain::recorded_required_chain;
use super::service_shared::ServiceShared;
use super::sync_own_generation::sync_own_generation;
use ::index::{now_ms, IndexOptions};
use ::repo_state::{choose_required_chain, RequiredChain, Vcs};
use ::shared::git::default_vcs;
use ::store::location::own_generation_file_path;
use ::store::registry::{GenerationRecord, JobTarget, OwnLayerKey, RegistryState, RegistryStore};
use ::store::StoreError;
use ::watch_sync::{classify_store_error, WatchSyncError};
use ::watcher::project_index::project_scan_config_in;

pub(super) fn own_generation_job(
    shared: &ServiceShared,
    root: &Path,
    folder: Option<&str>,
    cancel: Option<&AtomicBool>,
    deadline_ms: Option<u64>,
) -> Result<OwnGenerationOpened, WatchSyncError> {
    let store_error = |e: StoreError| classify_store_error(&e);
    let state_dir = shared.options.state_dir.as_path();
    let vcs = default_vcs();
    let key = own_layer_key(root, folder);
    adopt_after_rebuild(shared, &key).map_err(store_error)?;
    let GraphNeed::Ready(identities) = layer_graph_wait(shared, &vcs, root, folder) else {
        return Ok(OwnGenerationOpened::Waiting);
    };
    let registry = shared.registry.read().map_err(store_error)?;
    let recorded = recorded_required_chain(state_dir, &registry, &vcs, root, folder);
    let target = target_of(&vcs, root, key, recorded.as_ref(), identities)?;
    let left = deadline_ms.map(|at| move || job_time_left(at, shared.options.clock.now_ms()));
    let options = IndexOptions {
        scan: folder.map(|name| project_scan_config_in(root, name)),
        time_left: left.as_ref().map(|f| f as &dyn Fn() -> Duration),
        ..IndexOptions::default()
    };
    let current = current_generation(&registry, &target.key);
    if let Some(current) = current.filter(|current| current.pins == target.nearest) {
        let synced = sync_own_generation(state_dir, &vcs, root, &current.file, &target.pins, &options, cancel)?;
        if let Some((store, synced)) = synced {
            return Ok(OwnGenerationOpened::Opened(store, Some(synced)));
        }
    }
    let source = current
        .filter(|current| current.pins != target.nearest && same_shape(recorded.as_ref(), &target.chain));
    let graphs = target
        .nearest
        .iter()
        .map(|pin| {
            registry
                .graphs
                .iter()
                .find(|graph| graph.identity.as_ref() == Some(pin))
                .ok_or_else(|| store_error(StoreError::NotInRegistry { what: format!("graph {pin}") }))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let inputs = own_generation_inputs(&vcs, root)?;
    let job_target = JobTarget::Folder { key: target.key.clone(), chain: target.nearest.clone() };
    let job_id = shared.registry.queue_job(&job_target, &target.nearest).map_err(store_error)?;
    let generation = match shared.registry.prepare_own_generation(&target.key, &target.nearest) {
        Ok(generation) => generation,
        Err(error) => {
            end_graph_job(shared, job_id);
            return Err(store_error(error));
        }
    };
    let file = own_generation_file_path(&Path::new(&target.key.folder).join(&target.key.index_folder), generation);
    let record = own_generation_record(&target.key, generation, inputs, &graphs);
    let opened = build_own_generation(state_dir, &vcs, root, &target, source, &record, &file, &options, cancel)
        .and_then(|synced| {
            let store =
                publish_own_generation(shared, &vcs, root, folder, &target, generation, &file).map_err(store_error)?;
            Ok(store.map_or(OwnGenerationOpened::Waiting, |store| OwnGenerationOpened::Opened(store, Some(synced))))
        });
    if opened.is_err() {
        let prepared = RegistryStore::Generation { key: target.key, generation };
        if let Err(error) = shared.registry.discard_store(&prepared) {
            shared.log(&format!("could not discard own generation {generation} of {}: {error}", root.display()));
        }
    }
    end_graph_job(shared, job_id);
    opened
}

fn adopt_after_rebuild(shared: &ServiceShared, key: &OwnLayerKey) -> Result<(), StoreError> {
    let registry = shared.registry.read()?;
    if registry.rebuilt_at.is_some() && !registry.own_layers.iter().any(|layer| layer.key == *key) {
        shared.registry.adopt_own_layer(key, now_ms())?;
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

fn current_generation<'a>(registry: &'a RegistryState, key: &OwnLayerKey) -> Option<&'a GenerationRecord> {
    let layer = registry.own_layers.iter().find(|layer| layer.key == *key)?;
    layer.generations.iter().find(|generation| Some(generation.generation) == layer.current_generation)
}

fn same_shape(recorded: Option<&RequiredChain>, chain: &RequiredChain) -> bool {
    match (recorded, chain) {
        (
            Some(RequiredChain::Layers { branch: then, steps: before, .. }),
            RequiredChain::Layers { branch: now, steps: after, .. },
        ) => then == now && before.iter().map(|step| &step.branch).eq(after.iter().map(|step| &step.branch)),
        _ => false,
    }
}
