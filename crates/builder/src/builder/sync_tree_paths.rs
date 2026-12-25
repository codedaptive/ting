use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use ::index::{now_ms, sync_paths, IndexOptions, NoSearchSink};
use ::repo_state::{path_stays_inside, repository_rule_files, tree_scope, Vcs};
use ::store::Store;
use ::watch_sync::{classify_store_error, WatchSyncError};
use ::watcher::ChangeSet;

#[allow(clippy::too_many_arguments)]
pub(super) fn sync_tree_paths(
    vcs: &dyn Vcs,
    dir: &Path,
    store: &Store,
    tree: &Path,
    paths: &BTreeSet<String>,
    options: &IndexOptions,
    cancel: Option<&AtomicBool>,
) -> Result<(), WatchSyncError> {
    let changed: Vec<String> = paths.iter().filter(|path| path_stays_inside(path)).cloned().collect();
    if changed.is_empty() {
        return Ok(());
    }
    let scan = options.scan.clone().unwrap_or_default();
    let rules = repository_rule_files(vcs, dir)
        .map_err(|e| WatchSyncError::Failed(format!("could not read the rule files of {}: {e}", dir.display())))?;
    let scope = tree_scope(&rules, tree, &scan);
    store.begin_index_job(options.indexed_at.unwrap_or_else(now_ms)).map_err(|e| classify_store_error(&e))?;
    let changes = ChangeSet { changed, ..ChangeSet::default() };
    let options = IndexOptions { job_step: true, git: None, scan: Some(scan), ..options.clone() };
    let result = sync_paths(tree, store, &changes, &options, Some(&scope), &mut NoSearchSink, &mut |_| {}, cancel)
        .map_err(|e| classify_store_error(&e))?;
    if result.cancelled || !result.success {
        return Err(WatchSyncError::Failed(format!("the graph tree {} could not be synced", tree.display())));
    }
    Ok(())
}
