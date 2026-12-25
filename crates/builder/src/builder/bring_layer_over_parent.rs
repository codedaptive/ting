use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::bring_layer_paths::bring_layer_paths;
use super::graph_rule_files::graph_rule_files;
use super::parent_place::ParentPlace;
use super::scope_file_changed::scope_file_changed;
use crate::GraphTarget;
use ::index::{IndexOptions, MAX_SOURCE_FILE_SIZE_BYTES};
use ::repo_state::{commit_files, commit_scope_paths, Revision, Vcs, VcsError};
use ::store::registry::GraphRecord;
use ::store::Store;
use ::watch_sync::WatchSyncError;

#[allow(clippy::too_many_arguments)]
pub(super) fn bring_layer_over_parent(
    vcs: &dyn Vcs,
    parent: &GraphRecord,
    target: &GraphTarget,
    files: &BTreeMap<String, String>,
    in_scope: &BTreeSet<String>,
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
        return bring_layer_paths(&blobs, None, files, in_scope, store, tree, options, cancel);
    }
    let rules = graph_rule_files(vcs, dir)?;
    let scratch = tree.with_extension("parent-scope");
    let then = commit_scope_paths(vcs, dir, &revision, &rules, &scratch, MAX_SOURCE_FILE_SIZE_BYTES).map_err(failed)?;
    let place = ParentPlace {
        moved: &|path: &str| in_scope.contains(path) != then.contains(path),
        in_scope: &|path: &str| then.contains(path),
    };
    bring_layer_paths(&blobs, Some(&place), files, in_scope, store, tree, options, cancel)
}
