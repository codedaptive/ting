use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::sync_tree_paths::sync_tree_paths;
use ::index::IndexOptions;
use ::repo_state::{ChangeKind, Revision, Vcs};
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
    sync_tree_paths(vcs, dir, store, tree, &paths, options, cancel)?;
    Ok(true)
}
