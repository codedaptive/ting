use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use super::build_graph_file::build_graph_file;
use super::fill_graph_search::fill_graph_search;
use super::job_time_left::job_time_left;
use super::service_shared::ServiceShared;
use crate::queue::graph_identity_fields_of;
use crate::GraphTarget;
use ::index::{now_ms, IndexOptions, INDEXED_AT_COMMIT_KEY, MAX_SOURCE_FILE_SIZE_BYTES};
use ::repo_state::{materialize_commit, Revision, Vcs};
use ::store::identity::{graph_identity, IdentityRecord};
use ::store::registry::{Registry, RegistryState};
use ::store::{Store, StoreBatch};
use ::watch_sync::{classify_store_error, WatchSyncError};
use ::watcher::project_index::project_scan_config;

#[allow(clippy::too_many_arguments)]
pub(super) fn finish_graph_file(
    shared: &ServiceShared,
    handle: &Registry,
    id: &str,
    job_id: i64,
    vcs: &dyn Vcs,
    target: &GraphTarget,
    root_from_nothing: bool,
    registry: &RegistryState,
    preparing: &Path,
    tree: &Path,
    outside_inputs_digest: &str,
    cancel: Option<&AtomicBool>,
    deadline_ms: Option<u64>,
) -> Result<(Store, String), WatchSyncError> {
    let stopped = || {
        cancel.is_some_and(|flag| flag.load(Ordering::Acquire))
            .then(|| WatchSyncError::Failed(format!("the preparation of the graph at {} was stopped", target.commit)))
    };
    if let Some(folder) = preparing.parent() {
        std::fs::create_dir_all(folder)
            .map_err(|e| WatchSyncError::Failed(format!("could not make {}: {e}", folder.display())))?;
    }
    let files = materialize_commit(vcs, Path::new(&target.dir), &Revision(target.commit.clone()), tree, MAX_SOURCE_FILE_SIZE_BYTES)
        .map_err(|e| WatchSyncError::Failed(format!("could not read commit {}: {e}", target.commit)))?;
    if let Some(error) = stopped() {
        return Err(error);
    }
    let left = deadline_ms.map(|at| move || job_time_left(at, shared.options.clock.now_ms()));
    let options = IndexOptions {
        scan: Some(project_scan_config(tree, None)),
        scope_digest: Some(target.scope_digest.clone()),
        time_left: left.as_ref().map(|f| f as &dyn Fn() -> Duration),
        commit_tree: true,
        ..IndexOptions::default()
    };
    let store = build_graph_file(
        shared, handle, id, job_id, vcs, target, root_from_nothing, registry, preparing, tree, &files, &options, cancel,
    )?;
    if let Some(error) = stopped() {
        return Err(error);
    }
    fill_graph_search(shared, &store);
    let fields = graph_identity_fields_of(&target.key(), outside_inputs_digest);
    let identity = graph_identity(&fields);
    store
        .finish_index_job_recording(
            &StoreBatch::default(),
            &[(INDEXED_AT_COMMIT_KEY, target.commit.as_str())],
            &[],
            &IdentityRecord::Graph(fields),
            now_ms(),
        )
        .map_err(|e| classify_store_error(&e))?;
    if let Some(error) = stopped() {
        return Err(error);
    }
    Ok((store, identity))
}
