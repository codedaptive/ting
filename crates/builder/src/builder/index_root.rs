use std::path::Path;

use super::await_explicit_build::await_explicit_build;
use super::close_held_root::close_held_root;
use super::explicit_build::ExplicitBuild;
use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use crate::folder::{foreign_index_refusal, index_folder, release_writer_lock_in};
use crate::registry::own_layer_folder;
use ::host_lock::writer::{REBUILD_LOCK_FILE, WRITER_LOCK_FILE};
use ::index::discard_project_index;
use ::index::IndexResult;
use ::shared::git::{canonical_path, default_vcs};
use ::store::location::{database_path_in, is_initialized_in};
use ::watch_sync::WatchSyncError;

pub(super) fn index_root(
    shared: &ServiceShared,
    root: &str,
    folder: Option<&str>,
    quiet: bool,
    request: u64,
) -> Result<IndexResult, WatchSyncError> {
    let root = canonical_path(Path::new(root));
    let key = HoldKey::of(&root, folder);
    let rebuild_handed = loop {
        let state = shared.lock();
        if let Some(id) = super::queued_job::queued_job(&state, &key) {
            let (mut state, outcome) = super::await_job::await_job(shared, state, &id, &|_| None);
            if let Some(result) = state.take_build(&id) {
                return Ok(result);
            }
            outcome?;
            continue;
        }
        drop(state);
        match reserve(shared, &root, &key) {
            Ok(handed) => break handed,
            Err(_) if super::queued_job::queued_job(&shared.lock(), &key).is_some() => continue,
            Err(error) => return Err(error),
        }
    };
    match await_explicit_build(shared, &root, key, rebuild_handed, quiet, request)? {
        ExplicitBuild::Built(result) => Ok(result),
        ExplicitBuild::AlreadyInitialized => Err(WatchSyncError::Failed(format!(
            "the build of {} ended without building", root.display()
        ))),
    }
}

fn reserve(shared: &ServiceShared, root: &Path, key: &HoldKey) -> Result<bool, WatchSyncError> {
    let folder = key.folder.as_deref();
    let data_folder = index_folder(folder);
    if let Some(message) = foreign_index_refusal(root, data_folder.as_deref(), "index") {
        return Err(WatchSyncError::Failed(message));
    }
    if own_layer_folder(&default_vcs(), root) {
        super::await_layer_open::await_layer_open(shared, key)?;
        super::retry_failed_graph::retry_failed_graph(&mut shared.lock(), key);
        close_held_root(shared, root, folder).map_err(WatchSyncError::LockUnavailable)?;
        return Ok(true);
    }
    if !is_initialized_in(root, data_folder.as_deref()) {
        return Err(WatchSyncError::Failed(format!("{} is not initialized", root.display())));
    }
    let db = database_path_in(root, data_folder.as_deref());
    if ::store::Store::needs_rebuild(&db) {
        return match super::claim_init_root::claim_init_root(shared, root, key) {
            super::init_claim::InitClaim::Claimed => Ok(false),
            _ => Err(WatchSyncError::LockUnavailable(super::REBUILD_IN_PROGRESS_MESSAGE.into())),
        };
    }
    close_held_root(shared, root, folder).map_err(WatchSyncError::LockUnavailable)?;
    match discard_project_index(&db) {
        Ok(Some(warning)) => shared.log(&format!("{}: {warning}", key.root)),
        Ok(None) => {}
        Err(e) => {
            release_writer_lock_in(root, folder, REBUILD_LOCK_FILE);
            release_writer_lock_in(root, folder, WRITER_LOCK_FILE);
            shared.lock().building.remove(key);
            shared.notify();
            return Err(WatchSyncError::Failed(format!("could not discard the index of {}: {e}", key.root)));
        }
    }
    Ok(true)
}
