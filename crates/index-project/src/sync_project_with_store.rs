//! `sync_project_with_store`: shared sync composition for one-shot and retained writers.

use std::path::Path;
use std::sync::atomic::AtomicBool;

use crate::sync_project_with_store_counted::sync_project_with_store_counted;
use crate::project_index_error::ProjectIndexError;
use ::store::Store;
use ::watcher::ChangeSet;
use index_types::IndexOptions;
use index_types::IndexProgress;
use index_sync::SyncResult;
use ::search::search::corpus::SearchWriter;

/// Borrows the caller's store and takes/returns its search writer without closing the store. Opens and checks search
/// only when no writer is retained; a writer whose open or check warned is discarded and dropped before the sync,
/// which then runs without search. Named changes stay partial; `full_rescan` uses the whole-tree engine. A healthy
/// sidecar delta is compacted when due; a search or engine error triggers discard, with a warning if discard fails.
/// The caller keeps generation/ownership policy and decides whether to retain or drop the returned writer.
/// Search opens and cleanup use `store.path()`; `root` is only the project scan root. A retained search writer
/// must belong to this same store's database path: the caller keeps that pair coherent across calls.
/// An absent scan override loads `root`'s config once per call; an explicit scan replaces it, even when empty.
/// A whole-tree sync (`full_rescan`) that owns its job (`job_step` off) with `options.git` reads the scope digest
/// (`scope_digest`) here, before that config, and its finish records it (`sync_repo` reads it for an owned whole-tree
/// sync with git that arrives without one). A named sync and a job step keep the stored digest; an owned whole-tree
/// sync without git empties a non-empty one.
pub fn sync_project_with_store(
    root: &Path,
    store: &Store,
    search: &mut Option<SearchWriter>,
    changes: &ChangeSet,
    options: &IndexOptions<'_>,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<SyncResult, ProjectIndexError> {
    sync_project_with_store_counted(root, store, search, changes, options, progress, cancel).map(|(result, _)| result)
}
