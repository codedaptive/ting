use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::parent_place::ParentPlace;
use super::paths_to_bring::paths_to_bring;
use super::sync_tree_paths::sync_tree_paths;
use ::index::overlay::return_to_base;
use ::index::{now_ms, IndexOptions};
use super::graph_rule_files::graph_rule_files;
use ::repo_state::{tree_scope, ScopeVerdict, Vcs};
use ::store::layer_file::{HeldPath, LayerFileReads, LayerFileWrites};
use ::store::{Store, StoreError};
use ::watch_sync::{classify_store_error, WatchSyncError};

#[allow(clippy::too_many_arguments)]
pub(super) fn bring_layer_paths(
    vcs: &dyn Vcs,
    dir: &Path,
    parent: &BTreeMap<String, String>,
    parent_place: Option<&ParentPlace<'_>>,
    files: &BTreeMap<String, String>,
    store: &Store,
    tree: &Path,
    options: &IndexOptions,
    cancel: Option<&AtomicBool>,
) -> Result<(), WatchSyncError> {
    let store_error = |e: StoreError| classify_store_error(&e);
    let rules = graph_rule_files(vcs, dir)?;
    let scan = options.scan.clone().unwrap_or_default();
    let scope = tree_scope(&rules, tree, &scan);
    let tree_verdict = |path: &str| ScopeVerdict::of(path, tree, Some(&scan.overrides), &scope) == ScopeVerdict::InScope;
    let in_scope_now = |path: &str| parent_place.map_or_else(|| tree_verdict(path), |place| (place.in_scope_now)(path));
    let place_moved = |path: &str| parent_place.is_some_and(|place| (place.moved)(path));
    let in_scope_then = |path: &str| parent_place.map_or_else(|| in_scope_now(path), |place| (place.in_scope)(path));
    let held = LayerFileReads::held_paths(store).map_err(store_error)?;
    let tombstones = LayerFileReads::tombstones(store).map_err(store_error)?;
    let (returning, synced) = paths_to_bring(files, parent, &held, &tombstones, &place_moved);
    if !returning.is_empty() {
        let stamp = options.indexed_at.unwrap_or_else(now_ms);
        store.begin_index_job(stamp).map_err(store_error)?;
        return_to_base(store, &returning.iter().cloned().collect::<Vec<_>>(), stamp).map_err(store_error)?;
    }
    let holds = |path: &str| files.contains_key(path) && in_scope_now(path);
    let dropped: Vec<&str> =
        synced.iter().map(String::as_str).filter(|&path| parent_place.is_some() && !holds(path)).collect();
    sync_tree_paths(vcs, dir, store, tree, &synced, &excluding(options, &dropped), cancel)?;
    let held_before = |path: &str| parent.contains_key(path) && in_scope_then(path);
    record_held_paths(store, files, &returning, &synced, &holds, &held_before).map_err(store_error)
}

fn excluding<'a>(options: &IndexOptions<'a>, paths: &[&str]) -> IndexOptions<'a> {
    let mut scan = options.scan.clone().unwrap_or_default();
    scan.exclude.extend(paths.iter().copied().map(literal_pattern));
    IndexOptions { scan: Some(scan), ..options.clone() }
}

fn literal_pattern(path: &str) -> String {
    let mut pattern = String::from("/");
    for ch in path.chars() {
        if matches!(ch, '\\' | '*' | '?' | '[' | ']' | ' ') {
            pattern.push('\\');
        }
        pattern.push(ch);
    }
    pattern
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
