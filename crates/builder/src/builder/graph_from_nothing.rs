use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::bring_layer_over_parent::bring_layer_over_parent;
use super::graph_scope_paths::graph_scope_paths;
use super::job_cold_reservation::JobColdReservation;
use super::open_preparing_graph::open_preparing_graph;
use super::parent_graph::parent_graph;
use super::service_shared::ServiceShared;
use super::sync_tree_paths::sync_tree_paths;
use crate::GraphTarget;
use ::index::project_index::settle_search;
use ::index::{
    index_repo, is_sink_warning, now_ms, ColdReservations, IndexOptions, NoSearchSink, COLD_BUILD_FILES_PER_BATCH,
};
use ::repo_state::Vcs;
use ::search::search::corpus::SearchWriter;
use ::search::SearchSink;
use ::store::registry::RegistryState;
use ::store::Store;
use ::watch_sync::{classify_store_error, WatchSyncError};

#[allow(clippy::too_many_arguments)]
pub(super) fn graph_from_nothing(
    shared: &ServiceShared,
    id: &str,
    vcs: &dyn Vcs,
    target: &GraphTarget,
    registry: &RegistryState,
    preparing: &Path,
    tree: &Path,
    files: &BTreeMap<String, String>,
    options: &IndexOptions,
    cancel: Option<&AtomicBool>,
) -> Result<Store, WatchSyncError> {
    let state_dir = shared.options.state_dir.as_path();
    let store = open_preparing_graph(state_dir, registry, target.parent.as_deref(), preparing, true)
        .map_err(|e| classify_store_error(&e))?;
    let in_scope = graph_scope_paths(vcs, Path::new(&target.dir), tree)?;
    match target.parent.as_deref() {
        Some(parent) => {
            let parent = parent_graph(registry, parent)?;
            bring_layer_over_parent(vcs, parent, target, files, &in_scope, &store, tree, options, cancel)?;
        }
        None => build_root_with_search(shared, id, &store, tree, &in_scope, options, cancel)?,
    }
    Ok(store)
}

fn build_root_with_search(
    shared: &ServiceShared,
    id: &str,
    store: &Store,
    tree: &Path,
    in_scope: &BTreeSet<String>,
    options: &IndexOptions,
    cancel: Option<&AtomicBool>,
) -> Result<(), WatchSyncError> {
    let mut writer = SearchWriter::open(store.path())
        .inspect_err(|error| {
            shared.log(&format!("could not open the search index beside {}: {error}", store.path().display()))
        })
        .ok();
    let mut no_search = NoSearchSink;
    let search: &mut (dyn SearchSink + Send) = match writer.as_mut() {
        Some(writer) => writer,
        None => &mut no_search,
    };
    let mut warnings = build_root_graph(shared, id, store, tree, options, search, cancel)?;
    let indexed = store.file_paths().map_err(|e| classify_store_error(&e))?;
    let excluded = indexed.into_iter().filter(|path| !in_scope.contains(path)).collect();
    warnings.extend(sync_tree_paths(store, tree, &excluded, in_scope, options, search, cancel)?);
    warnings.retain(|warning| is_sink_warning(warning));
    let (_, discarded) = settle_search(writer, store.path(), !warnings.is_empty());
    for warning in warnings.iter().chain(&discarded) {
        shared.log(warning);
    }
    Ok(())
}

fn build_root_graph(
    shared: &ServiceShared,
    id: &str,
    store: &Store,
    tree: &Path,
    options: &IndexOptions,
    search: &mut (dyn SearchSink + Send),
    cancel: Option<&AtomicBool>,
) -> Result<Vec<String>, WatchSyncError> {
    store.begin_index_job(options.indexed_at.unwrap_or_else(now_ms)).map_err(|e| classify_store_error(&e))?;
    let reservation = JobColdReservation { book: &shared.cold_reservations, id };
    let options = IndexOptions {
        files_per_batch: COLD_BUILD_FILES_PER_BATCH,
        cold_reservations: Some(&reservation),
        job_step: true,
        ..options.clone()
    };
    let built = index_repo(tree, store, &options, search, &mut |_| {}, cancel);
    reservation.release();
    let built = built.map_err(|e| classify_store_error(&e))?;
    if built.cancelled || !built.success {
        return Err(WatchSyncError::Failed(format!("the root graph build of {} did not finish", tree.display())));
    }
    Ok(built.warnings)
}
