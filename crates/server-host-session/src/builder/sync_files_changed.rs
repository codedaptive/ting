//! `sync_files_changed`: how many files a builder sync changed.

use index_data::SyncResult;

/// The files the sync added, modified or removed, as the builder counts its own `filesChanged`
/// (crates/builder/src/builder/handle_request.rs).
pub(crate) fn sync_files_changed(sync: &SyncResult) -> usize {
    sync.added.len() + sync.modified.len() + sync.removed.len()
}
