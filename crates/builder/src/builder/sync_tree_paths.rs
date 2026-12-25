use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use ::index::{now_ms, sync_paths, IndexOptions, NoSearchSink};
use ::store::Store;
use ::watch_sync::{classify_store_error, WatchSyncError};
use ::watcher::ChangeSet;

pub(super) fn sync_tree_paths(
    store: &Store,
    tree: &Path,
    paths: &BTreeSet<String>,
    options: &IndexOptions,
    cancel: Option<&AtomicBool>,
) -> Result<(), WatchSyncError> {
    store.begin_index_job(options.indexed_at.unwrap_or_else(now_ms)).map_err(|e| classify_store_error(&e))?;
    let changes = ChangeSet { changed: paths.iter().cloned().collect(), ..ChangeSet::default() };
    let options = IndexOptions { job_step: true, git: None, ..options.clone() };
    let result = sync_paths(tree, store, &changes, &options, None, &mut NoSearchSink, &mut |_| {}, cancel)
        .map_err(|e| classify_store_error(&e))?;
    if result.cancelled || !result.success {
        return Err(WatchSyncError::Failed(format!("the graph tree {} could not be synced", tree.display())));
    }
    Ok(())
}
