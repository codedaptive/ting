
use std::path::Path;

use super::await_explicit_build::await_explicit_build;
use super::close_held_root::close_held_root;
use super::explicit_build::ExplicitBuild;
use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use crate::folder::{index_folder, release_writer_lock_in};
use ::host_lock::writer::{REBUILD_LOCK_FILE, WRITER_LOCK_FILE};
use ::index::discard_project_index;
use ::index::IndexResult;
use ::shared::git::canonical_path;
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
    let folder = key.folder.as_deref();
    let data_folder = index_folder(folder);
    if !is_initialized_in(&root, data_folder.as_deref()) {
        return Err(WatchSyncError::Failed(format!("{} is not initialized", root.display())));
    }
    let db = database_path_in(&root, data_folder.as_deref());
    let rebuild_handed = if ::store::Store::needs_rebuild(&db) {
        match super::claim_init_root::claim_init_root(shared, &root, &key) {
            super::init_claim::InitClaim::Claimed => false,
            _ => return Err(WatchSyncError::LockUnavailable(super::REBUILD_IN_PROGRESS_MESSAGE.into())),
        }
    } else {
        close_held_root(shared, &root, folder).map_err(WatchSyncError::LockUnavailable)?;
        match discard_project_index(&db) {
            Ok(Some(warning)) => shared.log(&format!("{}: {warning}", key.root)),
            Ok(None) => {}
            Err(e) => {
                release_writer_lock_in(&root, folder, REBUILD_LOCK_FILE);
                release_writer_lock_in(&root, folder, WRITER_LOCK_FILE);
                shared.lock().building.remove(&key);
                shared.notify();
                return Err(WatchSyncError::Failed(format!("could not discard the index of {}: {e}", key.root)));
            }
        }
        true
    };
    match await_explicit_build(shared, &root, key, rebuild_handed, quiet, request)? {
        ExplicitBuild::Built(result) => Ok(result),
        ExplicitBuild::AlreadyInitialized | ExplicitBuild::Seeded => Err(WatchSyncError::Failed(format!(
            "the build of {} ended without building", root.display()
        ))),
    }
}
