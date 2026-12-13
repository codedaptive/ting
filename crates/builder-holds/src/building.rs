use crate::hold::HoldKey;
use crate::service_shared::ServiceShared;
use crate::service_state::ServiceState;
use crate::wait::{await_job_until, JobOutcome};
use builder_queue::JobKind;
use std::sync::MutexGuard;
use std::time::Duration;

/// How long the wait sleeps between rechecks when nothing is announced: every removal from `building` is announced,
/// so this only bounds a missed wake-up.
const RECHECK: Duration = Duration::from_secs(1);

/// Waits, the lock released meanwhile, for the work under way on `key`. A `Seed` or `ColdBuild` job of `key` running
/// or waiting (`queued_job`) is waited for to its end (`await_job_until`, with no deadline, registered while the lock
/// still shows the job, so its outcome is kept): `JobEnded`. While `key` is in `building` with no such job (a discard,
/// close or removal under way, or an `init` readying it before its build is queued) it waits for the next announcement
/// and looks again. `key` out of `building` with nothing queued is `NothingQueued`; a stop meanwhile is `Stopping`
/// (a stop during the wait for a job ends it as `JobEnded` with the stop's `Failed` as the `outcome`).
/// The queue is looked at first, then `building`, then the stop.
pub fn await_work_under_way<'a>(
    shared: &'a ServiceShared,
    mut state: MutexGuard<'a, ServiceState>,
    key: &HoldKey,
) -> UnderWayEnd<'a> {
    loop {
        if let Some(id) = queued_job(&state, key) {
            let (state, outcome) = await_job_until(shared, state, &id, None, &|_| None);
            return UnderWayEnd::JobEnded { state, id, outcome };
        }
        if !state.building.contains(key) {
            return UnderWayEnd::NothingQueued;
        }
        if state.stopping {
            return UnderWayEnd::Stopping;
        }
        state = shared.wait(state, RECHECK);
    }
}

/// The id of the `Seed` or `ColdBuild` job of `key` (its root and folder) running or waiting in the queue, if there is
/// one.
pub fn queued_job(state: &ServiceState, key: &HoldKey) -> Option<String> {
    state
        .queue
        .find_queued(|job| {
            job.root == key.root && job.folder == key.folder && matches!(job.kind, JobKind::Seed | JobKind::ColdBuild)
        })
        .map(|job| job.id.clone())
}

/// How the wait for the work under way on a key ended.
pub enum UnderWayEnd<'a> {
    /// The `Seed` or `ColdBuild` job `id` of the key was waited for to its end: its `outcome`, and the lock the wait
    /// gave back (`state`), with this waiter already counted out of `waiters`.
    JobEnded { state: MutexGuard<'a, ServiceState>, id: String, outcome: JobOutcome },
    /// The key left `building` with no such job queued; the lock is released.
    NothingQueued,
    /// The service is stopping; the lock is released.
    Stopping,
}

/// Takes `request` out of the requests job `job`'s progress is pushed to (`progress_requests`), and the job's entry
/// with it when no request is left. A job or request not attached is left as it is.
pub fn detach_progress_request(state: &mut ServiceState, job: &str, request: u64) {
    let Some(requests) = state.progress_requests.get_mut(job) else {
        return;
    };
    requests.retain(|attached| *attached != request);
    if requests.is_empty() {
        state.progress_requests.remove(job);
    }
}
