use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::paths_to_bring::paths_to_bring;
use super::sync_tree_paths::sync_tree_paths;
use ::index::{IndexOptions, MAX_SOURCE_FILE_SIZE_BYTES};
use ::repo_state::{commit_files, Revision, Vcs};
use ::store::layer_file::{HeldPath, LayerFileReads, LayerFileWrites};
use ::store::{Store, StoreError};
use ::watch_sync::{classify_store_error, WatchSyncError};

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
    let store_error = |e: StoreError| classify_store_error(&e);
    let parent = commit_files(vcs, dir, &Revision(parent_commit.into()), MAX_SOURCE_FILE_SIZE_BYTES)
        .map_err(|e| WatchSyncError::Failed(format!("could not list the parent graph's commit {parent_commit}: {e}")))?;
    let held = LayerFileReads::held_paths(store).map_err(store_error)?;
    let tombstones = LayerFileReads::tombstones(store).map_err(store_error)?;
    let paths = paths_to_bring(files, &parent, &held, &tombstones);
    sync_tree_paths(store, tree, &paths, options, cancel)?;
    record_held_paths(store, files, &parent, &paths).map_err(store_error)
}

fn record_held_paths(
    store: &Store,
    files: &BTreeMap<String, String>,
    parent: &BTreeMap<String, String>,
    paths: &BTreeSet<String>,
) -> Result<(), StoreError> {
    let held: Vec<HeldPath> = paths
        .iter()
        .filter_map(|path| files.get(path).map(|blob| HeldPath { path: path.clone(), blob_id: Some(blob.clone()) }))
        .collect();
    let tombstones: Vec<&str> = paths
        .iter()
        .filter(|path| !files.contains_key(*path) && parent.contains_key(*path))
        .map(String::as_str)
        .collect();
    let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
    LayerFileWrites::replace_held_paths(store, &paths, &held, &tombstones)
}
