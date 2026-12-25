use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::graph_rule_files::graph_rule_files;
use super::sync_tree_paths::sync_tree_paths;
use ::index::IndexOptions;
use ::repo_state::{scope_paths, ChangeKind, Revision, Vcs};
use ::store::location::DEFAULT_INDEX_DIR;
use ::store::Store;
use ::watch_sync::{classify_store_error, WatchSyncError};
use ::watcher::is_scope_file;

#[allow(clippy::too_many_arguments)]
pub(super) fn bring_root_to_commit(
    vcs: &dyn Vcs,
    dir: &Path,
    from: &str,
    commit: &str,
    store: &Store,
    tree: &Path,
    options: &IndexOptions,
    cancel: Option<&AtomicBool>,
) -> Result<bool, WatchSyncError> {
    let Ok(changed) = vcs.changed_between(dir, &Revision(from.into()), &Revision(commit.into())) else {
        return Ok(false);
    };
    let mut paths: BTreeSet<String> = changed
        .into_iter()
        .flat_map(|change| match change.kind {
            ChangeKind::Renamed { from } => vec![change.path, from],
            _ => vec![change.path],
        })
        .collect();
    let in_scope = scope_paths(&graph_rule_files(vcs, dir)?, tree);
    if paths.iter().any(|path| is_scope_file(path, DEFAULT_INDEX_DIR)) {
        let indexed = BTreeSet::from_iter(store.file_paths().map_err(|e| classify_store_error(&e))?);
        paths.extend(in_scope.symmetric_difference(&indexed).cloned());
    }
    sync_tree_paths(store, tree, &paths, &in_scope, options, cancel)?;
    Ok(true)
}
