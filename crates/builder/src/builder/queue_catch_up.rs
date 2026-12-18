use super::hold_key::HoldKey;
use super::service_state::ServiceState;
use crate::{JobKind, QueuedJob};
use ::watch_sync::WatchSyncError;

pub(super) fn queue_catch_up(state: &mut ServiceState, key: &HoldKey) -> Result<String, WatchSyncError> {
    if let Some(job) = state.queue.find_waiting(|job| is_catch_up_of(job, key)) {
        return Ok(job.id.clone());
    }
    state
        .queue
        .enqueue(JobKind::CatchUp, &key.root, key.folder.as_deref(), &[])
        .map_err(|e| WatchSyncError::Failed(e.to_string()))
}

fn is_catch_up_of(job: &QueuedJob, key: &HoldKey) -> bool {
    job.kind == JobKind::CatchUp && job.root == key.root && job.folder == key.folder
}
