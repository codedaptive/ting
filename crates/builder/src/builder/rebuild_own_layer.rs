use std::ops::ControlFlow;
use std::path::Path;

use super::hold_key::HoldKey;
use super::job_deadline_at::job_deadline_at;
use super::own_generation_job::own_generation_job;
use super::own_generation_opened::OwnGenerationOpened;
use super::queue_cold_build::enqueue_cold_build;
use super::service_shared::ServiceShared;
use crate::registry::own_layer_folder;
use ::index::IndexResult;
use ::shared::git::default_vcs;
use ::watch_sync::WatchSyncError;

pub(super) fn rebuild_own_layer(
    shared: &ServiceShared,
    id: &str,
    root: &Path,
    folder: Option<&str>,
) -> Result<ControlFlow<String, Option<IndexResult>>, WatchSyncError> {
    if !own_layer_folder(&default_vcs(), root) {
        return Ok(ControlFlow::Continue(None));
    }
    let deadline_ms = job_deadline_at(&shared.lock().job_clocks, id);
    let cancel = shared.lock().cancellations.get(id).cloned();
    match own_generation_job(shared, root, folder, true, cancel.as_deref(), deadline_ms)? {
        OwnGenerationOpened::Waiting => queue_again(shared, id, root, folder).map(ControlFlow::Break),
        OwnGenerationOpened::Opened(_, None) => {
            Err(WatchSyncError::Failed(format!("no layer built for {}", root.display())))
        }
        OwnGenerationOpened::Opened(_, Some(mut synced)) => {
            synced.extraction.warnings.extend(synced.warnings);
            synced.extraction.success = synced.success;
            Ok(ControlFlow::Continue(Some(synced.extraction)))
        }
    }
}

fn queue_again(shared: &ServiceShared, id: &str, root: &Path, folder: Option<&str>) -> Result<String, WatchSyncError> {
    let key = HoldKey::of(root, folder);
    let mut state = shared.lock();
    if state.cancelled(id) {
        return Err(WatchSyncError::Failed(format!("the rebuild of {} was stopped", key.root)));
    }
    let next = enqueue_cold_build(&mut state, &key, false)?;
    state.rebuild_jobs.insert(next.clone());
    Ok(next)
}
