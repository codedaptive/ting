use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::build_own_generation::build_own_generation;
use super::end_registry_job::end_registry_job;
use super::generation_continues::generation_continues;
use super::own_generation_opened::OwnGenerationOpened;
use super::own_generation_progress::own_generation_progress;
use super::own_generation_record::own_generation_record;
use super::own_generation_target::OwnGenerationTarget;
use super::publish_own_generation::publish_own_generation;
use super::service_shared::ServiceShared;
use super::stopped_open_message::stopped_open_message;
use ::index::IndexOptions;
use ::repo_state::Vcs;
use ::store::identity::OwnGenerationInputs;
use ::store::location::own_generation_file_path;
use ::store::registry::{
    GenerationRecord, GraphRecord, JobTarget, Registry, RegistryState, RegistryStore, RetireOutcome, StoreState,
};
use ::store::StoreError;
use ::watch_sync::{classify_store_error, WatchSyncError};

#[allow(clippy::too_many_arguments)]
pub(super) fn prepare_own_generation(
    shared: &ServiceShared,
    handle: &Registry,
    vcs: &dyn Vcs,
    root: &Path,
    folder: Option<&str>,
    registry: &RegistryState,
    target: &OwnGenerationTarget,
    from_nothing: bool,
    source: Option<&GenerationRecord>,
    inputs: OwnGenerationInputs,
    pins: &[(&str, &GraphRecord)],
    options: &IndexOptions,
    cancel: Option<&AtomicBool>,
) -> Result<OwnGenerationOpened, WatchSyncError> {
    let store_error = |e: StoreError| classify_store_error(&e);
    let job_target = JobTarget::Folder { key: target.key.clone(), chain: target.nearest.clone() };
    let job_id = handle.queue_job(&job_target, &target.nearest).map_err(store_error)?;
    let stopped = stopped_generation(shared, handle, registry, target, from_nothing);
    let prepared = match stopped {
        Some(generation) => Ok(generation),
        None => handle.prepare_own_generation(&target.key, &target.nearest),
    };
    let opened = prepared.map_err(store_error).and_then(|generation| {
        let index_dir = Path::new(&target.key.folder).join(&target.key.index_folder);
        let file = own_generation_file_path(&index_dir, generation);
        let record = own_generation_record(&target.key, generation, inputs, pins);
        let source = source.filter(|_| stopped.is_none());
        let mut progress = own_generation_progress(shared, generation, cancel);
        let state_dir = shared.options.state_dir.as_path();
        let built = match build_own_generation(
            state_dir, vcs, root, target, source, &record, &file, options, &mut progress, cancel,
        ) {
            Err(error) if ::shared::stop_requested(cancel) => {
                let folder = &target.key.folder;
                shared.log(&format!("kept own generation {generation} of {folder} at its stop: {}", error.message()));
                Ok(None)
            }
            built => built,
        };
        let opened = built.and_then(|synced| {
            let Some(synced) = synced else { return Ok(None) };
            let store = publish_own_generation(shared, handle, vcs, root, folder, target, generation, &file)?;
            Ok(Some(store.map_or(OwnGenerationOpened::Waiting, |store| {
                OwnGenerationOpened::Opened(store, Some(synced))
            })))
        });
        match opened {
            Ok(Some(opened)) => Ok(opened),
            Ok(None) => Err(WatchSyncError::Failed(stopped_open_message(&root.to_string_lossy()))),
            Err(error) => {
                discard_generation(shared, handle, target, generation);
                Err(error)
            }
        }
    });
    end_registry_job(shared, handle, job_id);
    opened
}

fn stopped_generation(
    shared: &ServiceShared,
    handle: &Registry,
    registry: &RegistryState,
    target: &OwnGenerationTarget,
    from_nothing: bool,
) -> Option<u64> {
    let preparing: Vec<&GenerationRecord> = registry
        .own_layers
        .iter()
        .filter(|layer| layer.key == target.key)
        .flat_map(|layer| &layer.generations)
        .filter(|generation| generation.state == StoreState::Preparing)
        .collect();
    let stopped = preparing
        .iter()
        .find(|generation| !from_nothing && generation_continues(&shared.options.state_dir, generation, target))
        .map(|generation| generation.generation);
    for left in preparing.iter().filter(|generation| Some(generation.generation) != stopped) {
        discard_generation(shared, handle, target, left.generation);
    }
    stopped
}

fn discard_generation(shared: &ServiceShared, handle: &Registry, target: &OwnGenerationTarget, generation: u64) {
    let store = RegistryStore::Generation { key: target.key.clone(), generation };
    let folder = &target.key.folder;
    match handle.discard_store(&store) {
        Ok(RetireOutcome::Retired) => {}
        Ok(kept) => shared.log(&format!("kept own generation {generation} of {folder}: {kept:?}")),
        Err(error) => shared.log(&format!("could not discard own generation {generation} of {folder}: {error}")),
    }
}
