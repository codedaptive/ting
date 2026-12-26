use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::graph_scope_paths::graph_scope_paths;
use super::sync_tree_paths::sync_tree_paths;
use ::index::{IndexOptions, NoSearchSink};
use ::repo_state::{commit_files, Revision, Vcs};
use ::store::location::DEFAULT_INDEX_DIR;
use ::store::Store;
use ::watch_sync::{classify_store_error, WatchSyncError};
use ::watcher::is_scope_file;

#[allow(clippy::too_many_arguments)]
pub(super) fn bring_root_to_commit(
    vcs: &dyn Vcs,
    dir: &Path,
    from: &str,
    files: &BTreeMap<String, String>,
    store: &Store,
    tree: &Path,
    options: &IndexOptions,
    cancel: Option<&AtomicBool>,
) -> Result<bool, WatchSyncError> {
    let Ok(before) = commit_files(vcs, dir, &Revision(from.into())) else {
        return Ok(false);
    };
    let mut paths: BTreeSet<String> =
        before.keys().chain(files.keys()).filter(|path| before.get(*path) != files.get(*path)).cloned().collect();
    let in_scope = graph_scope_paths(vcs, dir, tree)?;
    if paths.iter().any(|path| is_scope_file(path, DEFAULT_INDEX_DIR)) {
        let indexed = BTreeSet::from_iter(store.file_paths().map_err(|e| classify_store_error(&e))?);
        paths.extend(in_scope.symmetric_difference(&indexed).cloned());
    }
    sync_tree_paths(store, tree, &paths, &in_scope, options, &mut NoSearchSink, cancel)?;
    Ok(true)
}
