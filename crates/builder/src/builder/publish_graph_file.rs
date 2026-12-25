use std::path::Path;

use super::branch_tips_now::branch_tips_now;
use super::discard_graph::discard_graph;
use super::end_registry_job::end_registry_job;
use super::graph_prepared::GraphPrepared;
use super::service_shared::ServiceShared;
use crate::GraphTarget;
use ::repo_state::Vcs;
use ::store::location::{
    graph_file_path, preparing_graph_file_path, remove_database_files, search_index_file_path, search_index_files,
};
use ::store::registry::{Publication, PublishOutcome, StoreState};
use ::store::{Store, StoreError};
use ::watch_sync::{classify_store_error, WatchSyncError};

#[allow(clippy::too_many_arguments)]
pub(super) fn publish_graph_file(
    shared: &ServiceShared,
    id: &str,
    vcs: &dyn Vcs,
    target: &GraphTarget,
    graph_id: i64,
    job_id: i64,
    store: Store,
    identity: String,
) -> Result<GraphPrepared, WatchSyncError> {
    let named = graph_file_path(&shared.options.state_dir, &identity);
    if named.exists() {
        drop(store);
        discard_graph(shared, graph_id, job_id);
        return Ok(GraphPrepared::AlreadyPublished { identity });
    }
    let published = seal_and_publish(shared, id, vcs, target, graph_id, job_id, store, &identity, &named);
    match &published {
        Err(_) => discard_graph(shared, graph_id, job_id),
        Ok(_) => end_registry_job(shared, job_id),
    }
    published
}

#[allow(clippy::too_many_arguments)]
fn seal_and_publish(
    shared: &ServiceShared,
    id: &str,
    vcs: &dyn Vcs,
    target: &GraphTarget,
    graph_id: i64,
    job_id: i64,
    store: Store,
    identity: &str,
    named: &Path,
) -> Result<GraphPrepared, WatchSyncError> {
    let store_error = |e: StoreError| classify_store_error(&e);
    let mut branches = shared.lock().queue.graph_branches(id);
    if !branches.contains(&target.branch) {
        branches.push(target.branch.clone());
    }
    for branch in &branches {
        shared.registry.add_graph_branch(graph_id, branch).map_err(store_error)?;
    }
    shared.registry.set_graph_state(graph_id, StoreState::Publishing, Some(identity)).map_err(store_error)?;
    before_seal(shared, graph_id, job_id, identity);
    match store.seal_graph_file(named) {
        Err(StoreError::LayerExists { .. }) => {
            remove_preparing_files(shared, graph_id);
            if let Err(error) = shared.registry.drop_unpublished_graph(graph_id) {
                shared.log(&format!("could not drop the unpublished graph {graph_id}: {error}"));
            }
            return Ok(GraphPrepared::AlreadyPublished { identity: identity.into() });
        }
        sealed => sealed.map_err(store_error)?,
    }
    before_publish(shared);
    let tips = branch_tips_now(vcs, Path::new(&target.dir), &branches);
    match shared.registry.publish(&Publication::Graph { graph_id, branch_tips: tips }).map_err(store_error)? {
        PublishOutcome::Published => Ok(GraphPrepared::Published { identity: identity.into() }),
        PublishOutcome::KeptWithoutPointer => Ok(GraphPrepared::KeptWithoutPointer { identity: identity.into() }),
        PublishOutcome::Discarded => Err(WatchSyncError::Failed(format!("graph {identity} was discarded at publication"))),
    }
}

fn remove_preparing_files(shared: &ServiceShared, graph_id: i64) {
    let preparing = preparing_graph_file_path(&shared.options.state_dir, graph_id);
    let search = search_index_file_path(&preparing);
    let tiers = search_index_files(&search).unwrap_or_else(|error| {
        shared.log(&format!("could not list the search files of {}: {error}", preparing.display()));
        Vec::new()
    });
    for file in [preparing, search].into_iter().chain(tiers) {
        if let Err(error) = remove_database_files(&file) {
            shared.log(&format!("could not remove {}: {error}", file.display()));
        }
    }
}

#[cfg(any(test, feature = "test-support"))]
fn before_seal(shared: &ServiceShared, graph_id: i64, job_id: i64, identity: &str) {
    let hook = shared.graph_before_seal.lock().unwrap_or_else(|e| e.into_inner()).clone();
    if let Some(hook) = hook {
        hook(graph_id, job_id, identity);
    }
}

#[cfg(not(any(test, feature = "test-support")))]
fn before_seal(_: &ServiceShared, _: i64, _: i64, _: &str) {}

#[cfg(any(test, feature = "test-support"))]
fn before_publish(shared: &ServiceShared) {
    let hook = shared.graph_before_publish.lock().unwrap_or_else(|e| e.into_inner()).clone();
    if let Some(hook) = hook {
        hook();
    }
}

#[cfg(not(any(test, feature = "test-support")))]
fn before_publish(_: &ServiceShared) {}
