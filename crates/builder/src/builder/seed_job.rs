use std::path::Path;

use super::end_job_clock::end_job_clock;
use super::hold_key::HoldKey;
use super::seed_now::seed_now;
use super::lineage_refusal::lineage_refusal;
use super::service_shared::ServiceShared;
use crate::QueuedJob;
use ::watch_sync::WatchSyncError;

pub(super) fn seed_job(shared: &ServiceShared, job: &QueuedJob) -> Result<(), WatchSyncError> {
    let outcome = match lineage_refusal(Path::new(&job.root)) {
        Some(over) => Err(WatchSyncError::Failed(over.message())),
        None => seed_now(shared, job),
    };
    let mut state = shared.lock();
    state.building.remove(&HoldKey::of(Path::new(&job.root), job.folder.as_deref()));
    if !state.cancelled(&job.id) {
        end_job_clock(&mut state, &job.id);
    }
    drop(state);
    shared.notify();
    outcome
}
