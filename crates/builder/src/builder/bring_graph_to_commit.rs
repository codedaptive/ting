use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::paths_to_bring::paths_to_bring;
use super::sync_tree_paths::sync_tree_paths;
use ::index::overlay::return_to_base;
use ::index::{now_ms, IndexOptions, MAX_SOURCE_FILE_SIZE_BYTES};
use ::repo_state::{
    commit_files, commit_tree_scope, repository_rule_files, scope_files_differ, tree_scope, Revision, ScopeVerdict, Vcs,
    VcsError,
};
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
    let parent_revision = Revision(parent_commit.into());
    let failed = |e: VcsError| WatchSyncError::Failed(format!("could not read the parent graph's commit {parent_commit}: {e}"));
    let parent = commit_files(vcs, dir, &parent_revision, MAX_SOURCE_FILE_SIZE_BYTES).map_err(failed)?;
    let rules = repository_rule_files(vcs, dir);
    let scan = options.scan.clone().unwrap_or_default();
    let scope = tree_scope(&rules, tree, &scan);
    let scope_moved = scope_files_differ(files, &parent);
    let scratch = tree.with_extension("parent-scope");
    let parent_scope = if scope_moved {
        Some(commit_tree_scope(vcs, dir, &parent_revision, &rules, &scratch).map_err(failed)?)
    } else {
        None
    };
    let in_scope_now = |path: &str| ScopeVerdict::of(path, tree, Some(&scan.overrides), &scope) == ScopeVerdict::InScope;
    let in_scope_then = |path: &str| match &parent_scope {
        Some((scan, scope)) => ScopeVerdict::of(path, tree, Some(&scan.overrides), scope) == ScopeVerdict::InScope,
        None => in_scope_now(path),
    };
    let place_moved = |path: &str| scope_moved && in_scope_now(path) != in_scope_then(path);
    let held = LayerFileReads::held_paths(store).map_err(store_error)?;
    let tombstones = LayerFileReads::tombstones(store).map_err(store_error)?;
    let (returning, synced) = paths_to_bring(files, &parent, &held, &tombstones, &place_moved);
    if !returning.is_empty() {
        let stamp = options.indexed_at.unwrap_or_else(now_ms);
        store.begin_index_job(stamp).map_err(store_error)?;
        return_to_base(store, &returning.iter().cloned().collect::<Vec<_>>(), stamp).map_err(store_error)?;
    }
    sync_tree_paths(vcs, dir, store, tree, &synced, options, cancel)?;
    let holds = |path: &str| files.contains_key(path) && in_scope_now(path);
    let held_before = |path: &str| parent.contains_key(path) && in_scope_then(path);
    record_held_paths(store, files, &returning, &synced, &holds, &held_before).map_err(store_error)
}

fn record_held_paths(
    store: &Store,
    files: &BTreeMap<String, String>,
    returning: &BTreeSet<String>,
    synced: &BTreeSet<String>,
    holds: &dyn Fn(&str) -> bool,
    held_before: &dyn Fn(&str) -> bool,
) -> Result<(), StoreError> {
    let held: Vec<HeldPath> = synced
        .iter()
        .filter(|path| holds(path.as_str()))
        .filter_map(|path| files.get(path).map(|blob| HeldPath { path: path.clone(), blob_id: Some(blob.clone()) }))
        .collect();
    let tombstones: Vec<&str> =
        synced.iter().filter(|path| !holds(path.as_str()) && held_before(path.as_str())).map(String::as_str).collect();
    let paths: Vec<&str> = returning.union(synced).map(String::as_str).collect();
    LayerFileWrites::replace_held_paths(store, &paths, &held, &tombstones)
}
