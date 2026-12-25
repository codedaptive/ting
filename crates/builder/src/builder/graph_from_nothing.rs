use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::bring_layer_over_parent::bring_layer_over_parent;
use super::graph_rule_files::graph_rule_files;
use super::job_cold_reservation::JobColdReservation;
use super::open_preparing_graph::open_preparing_graph;
use super::parent_graph::parent_graph;
use super::service_shared::ServiceShared;
use super::sync_tree_paths::sync_tree_paths;
use crate::GraphTarget;
use ::index::{index_repo, ColdReservations, IndexOptions, NoSearchSink, COLD_BUILD_FILES_PER_BATCH};
use ::repo_state::{scope_paths, Vcs};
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
    match target.parent.as_deref() {
        Some(parent) => {
            let parent = parent_graph(registry, parent)?;
            bring_layer_over_parent(vcs, parent, target, files, &store, tree, options, cancel)?;
        }
        None => {
            build_root_graph(shared, id, &store, tree, options, cancel)?;
            let in_scope = scope_paths(&graph_rule_files(vcs, Path::new(&target.dir))?, tree);
            let indexed = store.file_paths().map_err(|e| classify_store_error(&e))?;
            let excluded = indexed.into_iter().filter(|path| !in_scope.contains(path)).collect();
            sync_tree_paths(&store, tree, &excluded, &in_scope, options, cancel)?;
        }
    }
    Ok(store)
}

fn build_root_graph(
    shared: &ServiceShared,
    id: &str,
    store: &Store,
    tree: &Path,
    options: &IndexOptions,
    cancel: Option<&AtomicBool>,
) -> Result<(), WatchSyncError> {
    let reservation = JobColdReservation { book: &shared.cold_reservations, id };
    let options = IndexOptions {
        files_per_batch: COLD_BUILD_FILES_PER_BATCH,
        cold_reservations: Some(&reservation),
        ..options.clone()
    };
    let built = index_repo(tree, store, &options, &mut NoSearchSink, &mut |_| {}, cancel);
    reservation.release();
    let built = built.map_err(|e| classify_store_error(&e))?;
    if built.cancelled || !built.success {
        return Err(WatchSyncError::Failed(format!("the root graph build of {} did not finish", tree.display())));
    }
    Ok(())
}
