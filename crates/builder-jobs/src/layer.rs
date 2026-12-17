use builder_folder::{index_folder, is_rebuild_in_progress_in, lock_path_in, read_writer_lock_in};
use builder_holds::ServiceShared;
use builder_layers::open_layer_base;
use builder_registry::ProjectLayer;
use ccsrv_lock::lockfile::is_process_alive;
use host_lock_writer::{writer_lock_held_message, WRITER_LOCK_FILE};
use host_lock_rebuild::REBUILD_LOCK_FILE;
use index_overlay::{catch_up_overlay, OverlayError};
use index_types::IndexOptions;
use index_sync::SyncResult;
use shared_git::default_vcs;
use std::path::Path;
use store_location::database_path_in;
use store_handle::Store;
use watch_sync_errors::{classify_store_error, WatchSyncError};
use watcher_scope::project_index::project_scan_config_in;

/// Opens `layer`'s base read-only in the index folder `folder` (`open_layer_base`; None: the default folder, and one
/// folder for every layer, SPEC rule 39) and brings `root`'s overlay in that folder up to date with the working copy
/// at `root` (`catch_up_overlay`, git as the change source, default index options but for a named folder's scan,
/// `project_scan_config_in`, so the walk skips that folder): built when missing
/// or stale, finished when marked, rebuilt when current and `refresh` is set, or when its recorded scope digest
/// (`LAYER_SCOPE_DIGEST_KEY`) is absent, empty or not the folder's now. Returns the overlay's write handle and the sync
/// it ran, if any. Store errors go through `classify_store_error`; a base being written (`OverlayError::BaseMoving`)
/// and a version-control failure are `WatchSyncError::Failed` naming `root`.
pub(crate) fn layer_catch_up(
    shared: &ServiceShared,
    root: &Path,
    folder: Option<&str>,
    layer: &ProjectLayer,
    refresh: bool,
) -> Result<(Store, Option<SyncResult>), WatchSyncError> {
    let base = open_layer_base(&shared.options.state_dir, Path::new(&layer.base), folder)
        .map_err(|e| classify_store_error(&e.into()))?;
    let options =
        IndexOptions { scan: folder.map(|name| project_scan_config_in(root, name)), ..IndexOptions::default() };
    catch_up_overlay(
        &database_path_in(root, index_folder(folder).as_deref()),
        base,
        &default_vcs(),
        root,
        refresh,
        &options,
        &mut |_| {},
        None,
    )
    .map_err(|error| {
        let root = root.display();
        match error {
            OverlayError::Store(e) => classify_store_error(&e.into()),
            OverlayError::BaseMoving => {
                WatchSyncError::Failed(format!("the base of {root} is being written; its overlay is not current yet"))
            }
            OverlayError::NoRevision => {
                WatchSyncError::Failed(format!("the base of {root} records no revision to build its overlay against"))
            }
            OverlayError::Vcs(e) => WatchSyncError::Failed(format!("could not read the changes of {root}: {e}")),
        }
    })
}

/// `LockUnavailable` (the fork's `LockUnavailableError`) when another live process holds `rebuild.pid` of `root`'s
/// index in `folder` (an index rebuild) or its `writer.pid` (that folder's lock files: `lock_path_in`); `None` when the root is free for this process to write. A sync job asks
/// this before it writes, so its failure is the quiet, retried kind rather than a store error.
pub(crate) fn lock_unavailable(root: &Path, folder: Option<&str>) -> Option<WatchSyncError> {
    if is_rebuild_in_progress_in(root, folder) {
        let pid_path = lock_path_in(root, folder, REBUILD_LOCK_FILE);
        return Some(WatchSyncError::LockUnavailable(format!("an index rebuild holds {}", pid_path.display())));
    }
    let holder = read_writer_lock_in(root, folder, WRITER_LOCK_FILE)?;
    if holder.pid == std::process::id() || !is_process_alive(holder.pid) {
        return None;
    }
    let message = writer_lock_held_message(Some(&holder), &lock_path_in(root, folder, WRITER_LOCK_FILE));
    Some(WatchSyncError::LockUnavailable(message))
}
