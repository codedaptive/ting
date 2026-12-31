use std::path::Path;
use std::time::Instant;

use super::await_job_until::await_job_until;
use super::hold_key::HoldKey;
use super::job_outcome::JobOutcome;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::state_guard::StateGuard;
use super::sync_work_queued::sync_work_queued;
use crate::JobKind;
use ::watch_sync::WatchSyncError;

const WORK_GONE: &str = "the sync work left the queue without an outcome";

pub(super) fn await_sync_work<'a>(
    shared: &'a ServiceShared,
    state: StateGuard<'a>,
    key: &HoldKey,
    id: &str,
    kind: JobKind,
    paths: &[String],
    deadline: Option<Instant>,
) -> (StateGuard<'a>, JobOutcome) {
    let abandon = |state: &ServiceState| {
        let own = state.queue.find_queued(|job| job.id == id).is_some();
        (!own && !sync_work_queued(state, key, true) && !state.queue.has_unclaimed())
            .then(|| WORK_GONE.to_string())
    };
    let (mut state, outcome) = await_job_until(shared, state, id, deadline, &abandon);
    match outcome {
        Err(WatchSyncError::Failed(why)) if why == WORK_GONE => {
            if crate::registry::is_absent(Path::new(&key.root)) {
                return (state, Err(WatchSyncError::Failed(format!("{} is gone", key.root))));
            }
            let answer = requeue(shared, &mut state, key, kind, paths);
            (state, Err(answer))
        }
        outcome => (state, outcome),
    }
}

fn requeue(
    shared: &ServiceShared,
    state: &mut ServiceState,
    key: &HoldKey,
    kind: JobKind,
    paths: &[String],
) -> WatchSyncError {
    if let Err(e) = state.queue.enqueue(kind, &key.root, key.folder.as_deref(), paths) {
        return WatchSyncError::Failed(e.to_string());
    }
    shared.notify();
    WatchSyncError::NotHeld(format!("{} is not held by the index builder", key.root))
}
