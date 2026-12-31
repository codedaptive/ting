use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::parent_place::ParentPlace;
use super::paths_to_bring::paths_to_bring;
use super::sync_tree_paths::sync_tree_paths;
use ::index::overlay::return_to_base;
use ::index::{now_ms, IndexOptions, NoSearchSink};
use ::store::layer_file::{HeldPath, LayerFileReads, LayerFileWrites};
use ::store::{Store, StoreError};
use ::watch_sync::{classify_store_error, WatchSyncError};

#[allow(clippy::too_many_arguments)]
pub(super) fn bring_layer_paths(
    parent: &BTreeMap<String, String>,
    parent_place: Option<&ParentPlace<'_>>,
    files: &BTreeMap<String, String>,
    in_scope: &BTreeSet<String>,
    store: &Store,
    tree: &Path,
    options: &IndexOptions,
    cancel: Option<&AtomicBool>,
) -> Result<(), WatchSyncError> {
    let store_error = |e: StoreError| classify_store_error(&e);
    let place_moved = |path: &str| parent_place.is_some_and(|place| (place.moved)(path));
    let held = LayerFileReads::held_paths(store).map_err(store_error)?;
    let tombstones = LayerFileReads::tombstones(store).map_err(store_error)?;
    let (returning, synced) = paths_to_bring(files, parent, &held, &tombstones, &place_moved);
    if !returning.is_empty() {
        let stamp = options.indexed_at.unwrap_or_else(now_ms);
        store.begin_index_job(stamp).map_err(store_error)?;
        return_to_base(store, &returning.iter().cloned().collect::<Vec<_>>(), stamp).map_err(store_error)?;
    }
    sync_tree_paths(store, tree, &synced, in_scope, options, &mut NoSearchSink, cancel)?;
    let held_before = |path: &str| match parent_place {
        Some(place) => Ok(parent.contains_key(path) && (place.in_scope)(path)),
        None => store.base_file_hash(path).map(|hash| hash.is_some()),
    };
    record_held_paths(store, files, &returning, &synced, in_scope, &held_before).map_err(store_error)
}

fn record_held_paths(
    store: &Store,
    files: &BTreeMap<String, String>,
    returning: &BTreeSet<String>,
    synced: &BTreeSet<String>,
    in_scope: &BTreeSet<String>,
    held_before: &dyn Fn(&str) -> Result<bool, StoreError>,
) -> Result<(), StoreError> {
    let held: Vec<HeldPath> = synced
        .intersection(in_scope)
        .filter_map(|path| files.get(path).map(|blob| HeldPath { path: path.clone(), blob_id: Some(blob.clone()) }))
        .collect();
    let mut tombstones = Vec::new();
    for path in synced.difference(in_scope) {
        if held_before(path)? {
            tombstones.push(path.as_str());
        }
    }
    let paths: Vec<&str> = returning.union(synced).map(String::as_str).collect();
    LayerFileWrites::replace_held_paths(store, &paths, &held, &tombstones)
}
