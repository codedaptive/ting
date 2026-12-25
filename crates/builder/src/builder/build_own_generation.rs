use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::open_pinned_chain::open_pinned_chain;
use super::own_generation_failure::own_generation_failure;
use super::own_generation_target::OwnGenerationTarget;
use ::index::overlay::{base_claim, catch_up_overlay, catch_up_prepared, REQUIRED_CHAIN_KEY};
use ::index::{now_ms, IndexOptions, IndexProgress, SyncResult};
use ::repo_state::Vcs;
use ::store::identity::IdentityRecord;
use ::store::location::{remove_database_files, search_index_file_path};
use ::store::registry::GenerationRecord;
use ::store::{LayeredStore, Store, StoreBatch, StoreError};
use ::watch_sync::{classify_store_error, WatchSyncError};

#[allow(clippy::too_many_arguments)]
pub(super) fn build_own_generation(
    state_dir: &Path,
    vcs: &dyn Vcs,
    root: &Path,
    target: &OwnGenerationTarget,
    source: Option<&GenerationRecord>,
    record: &IdentityRecord,
    file: &Path,
    options: &IndexOptions,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<Option<SyncResult>, WatchSyncError> {
    let store_error = |e: StoreError| classify_store_error(&e);
    let unfinished = || WatchSyncError::Failed(format!("the own layer build of {} did not finish", root.display()));
    let options = IndexOptions {
        identity: Some(record.clone()),
        required_chain: Some(target.chain.clone()),
        ..options.clone()
    };
    let copied = match source {
        Some(source) => copy_generation(state_dir, vcs, root, target, source, file, &options, progress, cancel)?,
        None => None,
    };
    let (store, synced) = match copied {
        Some(copied) => copied,
        None => {
            let open_base = || open_pinned_chain(state_dir, &target.pins);
            let (store, synced) = catch_up_overlay(file, &open_base, vcs, root, &options, progress, cancel)
                .map_err(|error| own_generation_failure(root, error))?;
            (store, synced.ok_or_else(unfinished)?)
        }
    };
    if synced.cancelled {
        leave_to_continue(&store, target, record).map_err(store_error)?;
        store.close().map_err(store_error)?;
        return Ok(None);
    }
    if !synced.success {
        return Err(unfinished());
    }
    store.close().map_err(store_error)?;
    Ok(Some(synced))
}

#[allow(clippy::too_many_arguments)]
fn copy_generation(
    state_dir: &Path,
    vcs: &dyn Vcs,
    root: &Path,
    target: &OwnGenerationTarget,
    source: &GenerationRecord,
    file: &Path,
    options: &IndexOptions,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<Option<(Store, SyncResult)>, WatchSyncError> {
    let store_error = |e: StoreError| classify_store_error(&e);
    let failed = |error| own_generation_failure(root, error);
    let branches = target.pins.iter().map(|(_, branch)| branch.clone());
    let pins: Vec<(String, String)> = source.pins.iter().rev().cloned().zip(branches).collect();
    let below = open_pinned_chain(state_dir, &pins).map_err(store_error)?;
    let current = LayeredStore::open(&source.file, below).map_err(store_error)?.into_store();
    let open_base = || open_pinned_chain(state_dir, &target.pins);
    let claim = base_claim(open_base().map_err(store_error)?.as_ref()).map_err(failed)?;
    let copied = catch_up_prepared(&current, file, &open_base, &claim, vcs, root, options, progress, cancel)
        .map_err(failed)?;
    if copied.is_none() {
        for path in [file, &search_index_file_path(file)] {
            remove_database_files(path)
                .map_err(|e| WatchSyncError::Failed(format!("could not remove {}: {e}", path.display())))?;
        }
    }
    Ok(copied)
}

fn leave_to_continue(store: &Store, target: &OwnGenerationTarget, record: &IdentityRecord) -> Result<(), StoreError> {
    let chain = target.chain.to_record();
    let metadata = [(REQUIRED_CHAIN_KEY, chain.as_str())];
    store.finish_index_job_recording(&StoreBatch::default(), &metadata, &[], record, now_ms())?;
    store.begin_index_job(now_ms())
}
