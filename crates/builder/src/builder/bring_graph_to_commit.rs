use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::bring_layer_paths::bring_layer_paths;
use ::index::{IndexOptions, MAX_SOURCE_FILE_SIZE_BYTES};
use ::repo_state::{commit_files, Revision, Vcs};
use ::store::Store;
use ::watch_sync::WatchSyncError;

#[allow(clippy::too_many_arguments)]
pub(super) fn bring_graph_to_commit(
    vcs: &dyn Vcs,
    dir: &Path,
    parent_commit: &str,
    files: &BTreeMap<String, String>,
    store: &Store,
    tree: &Path,
    options: &IndexOptions,
    cancel: Option<&AtomicBool>,
) -> Result<(), WatchSyncError> {
    let parent = commit_files(vcs, dir, &Revision(parent_commit.into()), MAX_SOURCE_FILE_SIZE_BYTES)
        .map_err(|e| WatchSyncError::Failed(format!("could not read the parent graph's commit {parent_commit}: {e}")))?;
    bring_layer_paths(vcs, dir, &parent, None, files, store, tree, options, cancel)
}
