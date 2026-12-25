use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::bring_layer_paths::bring_layer_paths;
use super::parent_place::ParentPlace;
use super::scope_file_changed::scope_file_changed;
use crate::GraphTarget;
use ::index::{IndexOptions, MAX_SOURCE_FILE_SIZE_BYTES};
use super::graph_rule_files::graph_rule_files;
use ::repo_state::{commit_files, commit_scope_paths, scope_paths, Revision, Vcs, VcsError};
use ::store::registry::GraphRecord;
use ::store::Store;
use ::watch_sync::WatchSyncError;

#[allow(clippy::too_many_arguments)]
pub(super) fn bring_layer_over_parent(
    vcs: &dyn Vcs,
    parent: &GraphRecord,
    target: &GraphTarget,
    files: &BTreeMap<String, String>,
    store: &Store,
    tree: &Path,
    options: &IndexOptions,
    cancel: Option<&AtomicBool>,
) -> Result<(), WatchSyncError> {
    let dir = Path::new(&target.dir);
    let revision = Revision(parent.commit.clone());
    let failed = |e: VcsError| WatchSyncError::Failed(format!("could not read the parent graph's commit {}: {e}", parent.commit));
    let blobs = commit_files(vcs, dir, &revision, MAX_SOURCE_FILE_SIZE_BYTES).map_err(failed)?;
    if target.scope_digest == parent.scope_digest && !scope_file_changed(&blobs, files) {
        return bring_layer_paths(vcs, dir, &blobs, None, files, store, tree, options, cancel);
    }
    let rules = graph_rule_files(vcs, dir)?;
    let now = scope_paths(&rules, tree);
    let scratch = tree.with_extension("parent-scope");
    let then = commit_scope_paths(vcs, dir, &revision, &rules, &scratch, MAX_SOURCE_FILE_SIZE_BYTES).map_err(failed)?;
    let place = ParentPlace {
        moved: &|path: &str| now.contains(path) != then.contains(path),
        in_scope: &|path: &str| then.contains(path),
        in_scope_now: &|path: &str| now.contains(path),
    };
    bring_layer_paths(vcs, dir, &blobs, Some(&place), files, store, tree, options, cancel)
}
