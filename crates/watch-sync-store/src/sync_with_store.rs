//! `sync_with_store`: the store-backed sync a `SyncRunner` calls.

use std::path::Path;

use watch_sync_errors::classify_store_error;
use super::WatchSyncError;
use ::source_model::ScopeIgnore;
use store_handle::Store;
use index_engine::sync_paths;
use watcher_bursts::ChangeSet;
use index_types::IndexOptions;
use search_sink_api::SearchSink;
use index_sync::SyncResult;

/// `sync_paths` for one change set (a whole-tree `sync_repo` when it asks for a rescan) with the watcher's scope,
/// no progress and no cancel, its store error sorted into contention or failure (`classify_store_error`). A
/// `SyncRunner` is this inside a closure that owns the store, the options and the search sink.
pub fn sync_with_store(
    root: &Path,
    store: &Store,
    changes: &ChangeSet,
    options: &IndexOptions,
    scope: Option<&ScopeIgnore>,
    search: &mut dyn SearchSink,
) -> Result<SyncResult, WatchSyncError> {
    sync_paths(root, store, changes, options, scope, search, &mut |_| {}, None).map_err(|e| classify_store_error(&e.into()))
}
