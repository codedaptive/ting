use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::bring_graph_to_commit::bring_graph_to_commit;
use super::job_cold_reservation::JobColdReservation;
use super::newest_graph_source::newest_graph_source;
use super::open_preparing_graph::open_preparing_graph;
use super::service_shared::ServiceShared;
use super::snapshot_graph_source::snapshot_graph_source;
use crate::GraphTarget;
use ::index::{index_repo, ColdReservations, IndexOptions, NoSearchSink, COLD_BUILD_FILES_PER_BATCH};
use ::repo_state::Vcs;
use ::store::location::remove_database_files;
use ::store::registry::RegistryState;
use ::store::{Store, StoreError};
use ::watch_sync::{classify_store_error, WatchSyncError};

#[allow(clippy::too_many_arguments)]
pub(super) fn build_graph_file(
    shared: &ServiceShared,
    id: &str,
    vcs: &dyn Vcs,
    target: &GraphTarget,
    root_from_nothing: bool,
    registry: &RegistryState,
    preparing: &Path,
    tree: &Path,
    options: &IndexOptions,
    cancel: Option<&AtomicBool>,
) -> Result<Store, WatchSyncError> {
    let state_dir = shared.options.state_dir.as_path();
    let store_error = |e: StoreError| classify_store_error(&e);
    let dir = Path::new(&target.dir);
    let parent = target.parent.as_deref();
    let source = newest_graph_source(registry, target).filter(|source| !root_from_nothing && source.parent == target.parent);
    if let Some(source) = source {
        snapshot_graph_source(state_dir, registry, source, preparing).map_err(store_error)?;
        let store = open_preparing_graph(state_dir, registry, parent, preparing, false).map_err(store_error)?;
        if bring_graph_to_commit(vcs, dir, &source.commit, &target.commit, &store, tree, options, cancel)? {
            return Ok(store);
        }
        store.close().map_err(store_error)?;
        remove_database_files(preparing)
            .map_err(|e| WatchSyncError::Failed(format!("could not remove {}: {e}", preparing.display())))?;
    }
    let store = open_preparing_graph(state_dir, registry, parent, preparing, true).map_err(store_error)?;
    let Some(parent) = parent else {
        build_root_graph(shared, id, &store, tree, options, cancel)?;
        return Ok(store);
    };
    let from = registry
        .graphs
        .iter()
        .find(|graph| graph.identity.as_deref() == Some(parent))
        .map(|graph| graph.commit.as_str())
        .ok_or_else(|| WatchSyncError::Failed(format!("the graph registry records no parent graph {parent}")))?;
    if !bring_graph_to_commit(vcs, dir, from, &target.commit, &store, tree, options, cancel)? {
        return Err(WatchSyncError::Failed(format!(
            "could not read the changes from the parent graph's commit {from} to {}",
            target.commit
        )));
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
