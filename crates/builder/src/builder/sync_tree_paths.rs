use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use ::index::{now_ms, sync_paths_judged, IndexOptions};
use ::repo_state::path_stays_inside;
use ::search::SearchSink;
use ::store::Store;
use ::watch_sync::{classify_store_error, WatchSyncError};
use ::watcher::ChangeSet;

pub(super) fn sync_tree_paths(
    store: &Store,
    tree: &Path,
    paths: &BTreeSet<String>,
    in_scope: &BTreeSet<String>,
    options: &IndexOptions,
    search: &mut dyn SearchSink,
    cancel: Option<&AtomicBool>,
) -> Result<Vec<String>, WatchSyncError> {
    let changed: Vec<String> = paths.iter().filter(|path| path_stays_inside(path)).cloned().collect();
    if changed.is_empty() {
        return Ok(Vec::new());
    }
    store.begin_index_job(options.indexed_at.unwrap_or_else(now_ms)).map_err(|e| classify_store_error(&e))?;
    let changes = ChangeSet { changed, ..ChangeSet::default() };
    let options = IndexOptions { job_step: true, git: None, ..options.clone() };
    let judge = |path: &str| in_scope.contains(path);
    let result = sync_paths_judged(tree, store, &changes, &options, &judge, search, &mut |_| {}, cancel)
        .map_err(|e| classify_store_error(&e))?;
    if result.cancelled || !result.success {
        return Err(WatchSyncError::Failed(format!("the graph tree {} could not be synced", tree.display())));
    }
    Ok(result.warnings)
}
