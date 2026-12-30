use std::io::ErrorKind;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::discard_graph::discard_graph;
use super::end_registry_job::end_registry_job;
use super::finish_graph_file::finish_graph_file;
use super::graph_prepared::GraphPrepared;
use super::graph_preparing_tree::graph_preparing_tree;
use super::publish_graph_file::publish_graph_file;
use super::service_shared::ServiceShared;
use crate::queue::published_graph;
use crate::GraphTarget;
use ::repo_state::outside_inputs_digest;
use ::shared::git::default_vcs;
use ::store::registry::{JobTarget, PreparingGraph};
use ::store::StoreError;
use ::watch_sync::{classify_store_error, WatchSyncError};

pub(super) fn prepare_graph_job(
    shared: &ServiceShared,
    id: &str,
    target: &GraphTarget,
    root_from_nothing: bool,
    cancel: Option<&AtomicBool>,
    deadline_ms: Option<u64>,
    depth: impl FnOnce() -> Option<usize>,
) -> Result<Option<GraphPrepared>, WatchSyncError> {
    let store_error = |e: StoreError| classify_store_error(&e);
    let vcs = default_vcs();
    let outside = outside_inputs_digest(&vcs, Path::new(&target.dir));
    let handle = shared.registry();
    let registry = handle.read().map_err(store_error)?;
    if let Some(identity) = published_graph(&registry, &target.key(), &outside).and_then(|graph| graph.identity.clone()) {
        return Ok(Some(GraphPrepared::AlreadyPublished { identity }));
    }
    let job_target = JobTarget::Branch {
        repository: target.repository.clone(),
        branch: target.branch.clone(),
        commit: target.commit.clone(),
    };
    let job_id = handle.queue_job(&job_target, target.parent.as_slice()).map_err(store_error)?;
    let preparing = PreparingGraph {
        repository: target.repository.clone(),
        branch: target.branch.clone(),
        commit: target.commit.clone(),
        parent: target.parent.clone(),
        scope_digest: target.scope_digest.clone(),
    };
    let (graph_id, preparing) = match handle.prepare_graph(&preparing) {
        Ok(prepared) => prepared,
        Err(error) => {
            end_registry_job(shared, &handle, job_id);
            return Err(store_error(error));
        }
    };
    if let Err(error) = handle.hold_graph(job_id, graph_id) {
        discard_graph(shared, &handle, graph_id, job_id);
        return Err(store_error(error));
    }
    let tree = graph_preparing_tree(&preparing);
    let finished = finish_graph_file(
        shared, &handle, id, job_id, &vcs, target, root_from_nothing, &registry, &preparing, &tree, &outside, cancel,
        deadline_ms,
    );
    remove_tree(shared, &tree);
    ready_to_publish(finished, depth, || discard_graph(shared, &handle, graph_id, job_id))?
        .map(|(store, identity)| {
            publish_graph_file(shared, &handle, id, &vcs, target, graph_id, job_id, store, identity)
        })
        .transpose()
}

fn ready_to_publish<T>(
    finished: Result<T, WatchSyncError>,
    depth: impl FnOnce() -> Option<usize>,
    discard: impl FnOnce(),
) -> Result<Option<T>, WatchSyncError> {
    let ready = finished.map(|graph| depth().is_none().then_some(graph));
    if !matches!(ready, Ok(Some(_))) {
        discard();
    }
    ready
}

fn remove_tree(shared: &ServiceShared, tree: &Path) {
    match std::fs::remove_dir_all(tree) {
        Err(error) if error.kind() != ErrorKind::NotFound => {
            shared.log(&format!("could not remove {}: {error}", tree.display()));
        }
        _ => {}
    }
}

#[cfg(test)]
#[path = "prepare_graph_job_tests.rs"]
mod prepare_graph_job_tests;
