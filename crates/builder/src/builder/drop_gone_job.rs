use std::path::Path;

use super::finish_job::finish_job;
use super::hold_key::HoldKey;
use super::push_queue_places::push_queue_places;
use super::service_shared::ServiceShared;
use super::state_guard::StateGuard;
use super::JobEvent;
use crate::QueuedJob;
use ::watch_sync::WatchSyncError;

pub(super) fn drop_gone_job<'a>(
    shared: &'a ServiceShared,
    state: StateGuard<'a>,
    job: &QueuedJob,
) -> (StateGuard<'a>, bool) {
    if !job.kind.needs_root() || Path::new(&job.root).is_dir() {
        return (state, false);
    }
    drop(state);
    push_queue_places(shared);
    let message = format!("{} is gone", job.root);
    shared.job_line(&JobEvent::End {
        kind: job.kind,
        root: job.root.clone(),
        error: Some(message.clone()),
    });
    let mut state = shared.lock();
    state.base_moving.remove(&HoldKey {
        root: job.root.clone(),
        folder: job.folder.clone(),
    });
    let notes = finish_job(&mut state, job, Err(WatchSyncError::Failed(message)), None);
    shared.notify();
    drop(state);
    notes.iter().for_each(|line| shared.log(line));
    (shared.lock(), true)
}
