use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::graph_rule_files::graph_rule_files;
use super::sync_tree_paths::sync_tree_paths;
use ::index::IndexOptions;
use ::repo_state::{scope_paths, ChangeKind, Revision, Vcs};
use ::store::Store;
use ::watch_sync::WatchSyncError;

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
    let paths: BTreeSet<String> = changed
        .into_iter()
        .flat_map(|change| match change.kind {
            ChangeKind::Renamed { from } => vec![change.path, from],
            _ => vec![change.path],
        })
        .collect();
    let in_scope = scope_paths(&graph_rule_files(vcs, dir)?, tree);
    sync_tree_paths(store, tree, &paths, &in_scope, options, cancel)?;
    Ok(true)
}
