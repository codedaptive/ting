use std::io::ErrorKind;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::open_pinned_base::open_pinned_base;
use super::open_pinned_chain::open_pinned_chain;
use super::own_generation_failure::own_generation_failure;
use super::own_generation_target::OwnGenerationTarget;
use ::index::overlay::{catch_up_overlay, sync_current_overlay, REQUIRED_CHAIN_KEY};
use ::index::{now_ms, IndexOptions, SyncResult};
use ::repo_state::Vcs;
use ::store::identity::IdentityRecord;
use ::store::registry::GenerationRecord;
use ::store::{LayeredStore, Store, StoreBatch, StoreError};
use ::watch_sync::{classify_store_error, WatchSyncError};

const PREPARING_FOLDER: &str = "preparing";
const PREPARING_FILE: &str = "generation.db";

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
    cancel: Option<&AtomicBool>,
) -> Result<SyncResult, WatchSyncError> {
    let Some(source) = source else {
        let options = IndexOptions { identity: Some(record.clone()), ..options.clone() };
        let (store, synced) = bring_up(state_dir, vcs, root, target, file, &options, cancel)?;
        store.close().map_err(|e| classify_store_error(&e))?;
        return Ok(synced);
    };
    let folder = file.with_file_name(PREPARING_FOLDER);
    let copied = remove_folder(&folder)
        .and_then(|()| copy_generation(state_dir, vcs, root, target, source, record, &folder, file, options, cancel));
    let removed = remove_folder(&folder);
    let synced = copied?;
    removed.map(|()| synced)
}

#[allow(clippy::too_many_arguments)]
fn copy_generation(
    state_dir: &Path,
    vcs: &dyn Vcs,
    root: &Path,
    target: &OwnGenerationTarget,
    source: &GenerationRecord,
    record: &IdentityRecord,
    folder: &Path,
    file: &Path,
    options: &IndexOptions,
    cancel: Option<&AtomicBool>,
) -> Result<SyncResult, WatchSyncError> {
    let store_error = |e: StoreError| classify_store_error(&e);
    let copy = folder.join(PREPARING_FILE);
    let branches = target.pins.iter().map(|(_, branch)| branch.clone());
    let pins: Vec<(String, String)> = source.pins.iter().rev().cloned().zip(branches).collect();
    let chain = open_pinned_chain(state_dir, &pins).map_err(store_error)?;
    LayeredStore::open(&source.file, chain)
        .and_then(|current| current.snapshot_graph(&copy))
        .map_err(store_error)?;
    let (store, synced) = bring_up(state_dir, vcs, root, target, &copy, options, cancel)?;
    store
        .finish_index_job_recording(&StoreBatch::default(), &[], &[], record, now_ms())
        .map_err(store_error)?;
    store.snapshot_graph(file).map_err(store_error)?;
    store.close().map_err(store_error)?;
    Ok(synced)
}

fn bring_up(
    state_dir: &Path,
    vcs: &dyn Vcs,
    root: &Path,
    target: &OwnGenerationTarget,
    file: &Path,
    options: &IndexOptions,
    cancel: Option<&AtomicBool>,
) -> Result<(Store, SyncResult), WatchSyncError> {
    let failed = |error| own_generation_failure(root, error);
    let open_base = || open_pinned_base(state_dir, &target.pins);
    let (store, synced) =
        catch_up_overlay(file, &open_base, vcs, root, options, &mut |_| {}, cancel).map_err(failed)?;
    let synced = match synced {
        Some(synced) => synced,
        None => sync_current_overlay(&store, vcs, root, None, options, cancel).map_err(failed)?,
    };
    if synced.cancelled || !synced.success {
        return Err(WatchSyncError::Failed(format!("the own layer build of {} did not finish", root.display())));
    }
    store
        .set_metadata(REQUIRED_CHAIN_KEY, &target.chain.to_record(), now_ms())
        .map_err(|e| classify_store_error(&e))?;
    Ok((store, synced))
}

fn remove_folder(folder: &Path) -> Result<(), WatchSyncError> {
    match std::fs::remove_dir_all(folder) {
        Err(error) if error.kind() != ErrorKind::NotFound => {
            Err(WatchSyncError::Failed(format!("could not remove {}: {error}", folder.display())))
        }
        _ => Ok(()),
    }
}
