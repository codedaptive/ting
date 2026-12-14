use crate::search::{put_back_search, take_hold_search};
use builder_holds::{HoldKey, ServiceShared};
use builder_queue::{JobKind, QueuedJob};
use index_overlay::sync_base;
use index_project::sync_project_with_store;
use index_types::IndexOptions;
use index_sync::SyncResult;
use shared_git::default_vcs;
use std::path::Path;
use std::sync::Arc;
use store_schema::{LAYER_KIND_KEY, LAYER_KIND_OVERLAY};
use store_handle::Store;
use store_kit::StoreError;
use watch_sync_errors::{classify_store_error, WatchSyncError};
use watcher_scope::project_index::project_scan_config_in;
use watcher_bursts::ChangeSet;

/// The sync of an index root held as `store` under `generation`, with the hold's search writer: refused when `store`
/// is an overlay (`held_overlay`), else the paths of a `watch-sync` that names some, or `sync_base` of the whole root.
/// A named folder (`key.folder`) syncs with `project_scan_config_in` as its scan, so its walk skips that folder.
pub(crate) fn index_sync(
    shared: &ServiceShared,
    job: &QueuedJob,
    key: &HoldKey,
    store: &Arc<Store>,
    generation: u64,
) -> Result<SyncResult, WatchSyncError> {
    if held_overlay(store) {
        return Err(WatchSyncError::Failed(format!("{} is no longer registered over a base", job.root)));
    }
    let path = Path::new(&job.root);
    let mut search = take_hold_search(shared, key, generation, store);
    let vcs = default_vcs();
    let scan = key.folder.as_deref().map(|name| project_scan_config_in(path, name));
    let options = IndexOptions { git: Some(&vcs), scan, ..IndexOptions::default() };
    let synced = if job.kind == JobKind::WatchSync && !job.paths.is_empty() {
        let changes = ChangeSet { changed: job.paths.clone(), ..ChangeSet::default() };
        sync_project_with_store(path, store, &mut search, &changes, &options, &mut |_| {}, None)
    } else {
        sync_base(path, store, &mut search, &vcs, &options, &mut |_| {}, None)
    };
    match synced {
        Ok(result) => {
            put_back_search(shared, key, generation, search);
            Ok(result)
        }
        Err(error) => {
            error.warnings.iter().for_each(|warning| shared.log(&format!("{}: {warning}", job.root)));
            Err(classify_store_error(&error.error.into()))
        }
    }
}

/// Whether the held `store` is an overlay's write handle: its layer kind reads `LAYER_KIND_OVERLAY`, or its read is
/// refused as a stale layer (only an overlay answers that).
fn held_overlay(store: &Store) -> bool {
    match store.metadata(LAYER_KIND_KEY) {
        Ok(kind) => kind.as_deref() == Some(LAYER_KIND_OVERLAY),
        Err(error) => matches!(error, StoreError::StaleLayer { .. }),
    }
}

/// The successful result of a layer catch-up that found its overlay current and synced nothing.
pub(crate) fn nothing_synced() -> SyncResult {
    let mut extraction = index_data::IndexResult::new(0, 0.0);
    extraction.success = true;
    SyncResult {
        success: true,
        cancelled: false,
        files_checked: 0,
        added: Vec::new(),
        modified: Vec::new(),
        removed: Vec::new(),
        unchanged: 0,
        failed: Vec::new(),
        nodes_removed: 0,
        edges_reattached: 0,
        references_resurrected: 0,
        extraction,
        warnings: Vec::new(),
    }
}
