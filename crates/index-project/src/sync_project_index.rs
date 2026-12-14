//! `sync_project_index`: a one-shot incremental sync with a store and search sidecar.

use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use crate::sync_project_with_store::sync_project_with_store;
use crate::project_index_error::ProjectIndexError;
use store_handle::Store;
use watcher_bursts::ChangeSet;
use index_types::IndexOptions;
use index_data::IndexProgress;
use index_sync::SyncResult;

/// Reconciles the project's whole tree through the same composition used by retained builder jobs. Opens a store
/// with `store_busy_timeout`, checks/opens the search writer (dropping one whose check warned), syncs, compacts its
/// delta when due and settles it, then closes both writers. Sidecar failures are result warnings; store failures are
/// errors. An absent scan override loads `root`'s config once per sync; an explicit scan replaces it, even when
/// empty. Other options, progress and cancellation reach the engine unchanged. Default options keep sync
/// transactions to one file.
/// The caller selects `db_path` once through `database_path` (or `database_path_in` for an index kept in a named
/// folder, with `index_folder` of `options.scan` (when it is `Some`) set to that folder so the walk skips it); the store
/// and search use that database file unchanged, without selecting a location. `root` remains the project scan root, not the database's parent.
///
/// Lock policy belongs to the caller: no writer or rebuild lock is acquired, checked or released here. A builder
/// with an already-held store uses the shared borrowed-store composition rather than closing its hold per sync.
/// If both the engine and store close fail, the engine error remains primary.
pub fn sync_project_index(
    root: &Path,
    db_path: &Path,
    options: &IndexOptions<'_>,
    store_busy_timeout: Duration,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<SyncResult, ProjectIndexError> {
    let store = Store::open_writer_with_busy_timeout(db_path, store_busy_timeout)
        .map_err(|error| ProjectIndexError {
            error,
            warnings: Vec::new(),
        })?;
    let mut search = None;
    let changes = ChangeSet {
        full_rescan: true,
        ..ChangeSet::default()
    };
    let synced = sync_project_with_store(
        root,
        &store,
        &mut search,
        &changes,
        options,
        progress,
        cancel,
    );
    let closed = store.close();
    drop(search);
    synced.and_then(|result| {
        closed.map(|()| result).map_err(|error| ProjectIndexError {
            error,
            warnings: Vec::new(),
        })
    })
}
