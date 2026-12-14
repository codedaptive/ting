use crate::service_shared::ServiceShared;
use crate::service_state::ServiceState;
use index_sync::SyncResult;
use std::sync::MutexGuard;
use std::time::{Duration, Instant};
use watch_sync_errors::WatchSyncError;

/// `await_job_until` with no deadline: waits until job `id` has finished (following each retry the queue gives it, to
/// the outcome of the last one), the service stops, or `abandon` gives a reason to stop waiting.
pub fn await_job<'a>(
    shared: &'a ServiceShared,
    state: MutexGuard<'a, ServiceState>,
    id: &str,
    abandon: &dyn Fn(&ServiceState) -> Option<String>,
) -> (MutexGuard<'a, ServiceState>, JobOutcome) {
    await_job_until(shared, state, id, None, abandon)
}

/// How long a waiter sleeps between rechecks when nothing is announced: every change is announced, so this only
/// bounds a missed wake-up.
const RECHECK: Duration = Duration::from_secs(1);

/// The reason a wait that reached its deadline fails with.
pub const DEADLINE_PASSED: &str = "the wait for the job outlasted its deadline";

/// Waits, the lock released meanwhile, until job `id` has finished (its outcome), the service stops, `abandon`
/// gives a reason to stop waiting (the hold the job was for was released), or `deadline` passes: the last three are
/// a `Failed` with the reason, the deadline's being `DEADLINE_PASSED`. A job the queue retried has no outcome of its
/// own: the wait follows each retry the queue gives it (`retries`, where `finish_job` has already counted this waiter
/// on the retry) and answers with the outcome of the last one. An outcome already recorded wins over all three. No
/// sleep runs past the deadline, so the wait ends within it, give or take taking the lock again. Several callers may
/// wait on one job (a coalesced sync); each gets the outcome. Takes the guard the job was queued under, so the job
/// cannot finish before the waiter is counted.
pub fn await_job_until<'a>(
    shared: &'a ServiceShared,
    mut state: MutexGuard<'a, ServiceState>,
    id: &str,
    deadline: Option<Instant>,
    abandon: &dyn Fn(&ServiceState) -> Option<String>,
) -> (MutexGuard<'a, ServiceState>, JobOutcome) {
    let mut current = id.to_string();
    *state.waiters.entry(current.clone()).or_default() += 1;
    loop {
        if let Some(next) = state.retries.get(&current).cloned() {
            leave(&mut state, &current);
            current = next;
            continue;
        }
        let left = deadline.map(|deadline| deadline.saturating_duration_since(Instant::now()));
        let outcome = match state.outcomes.get(&current) {
            Some(outcome) => Some(outcome.clone()),
            None if state.stopping => Some(Err(WatchSyncError::Failed("the index builder is stopping".into()))),
            None => abandon(&state)
                .or_else(|| (left == Some(Duration::ZERO)).then(|| DEADLINE_PASSED.to_string()))
                .map(|why| Err(WatchSyncError::Failed(why))),
        };
        if let Some(outcome) = outcome {
            leave(&mut state, &current);
            return (state, outcome);
        }
        state = shared.wait(state, left.map_or(RECHECK, |left| left.min(RECHECK)));
    }
}

/// One waiter of `id` is done; the last one drops the kept job and maintenance outcomes and the retry it was followed
/// to.
fn leave(state: &mut ServiceState, id: &str) {
    let Some(count) = state.waiters.get_mut(id) else { return };
    *count = count.saturating_sub(1);
    if *count == 0 {
        state.waiters.remove(id);
        state.outcomes.remove(id);
        state.maintenance.remove(id);
        state.retries.remove(id);
    }
}

/// A sync job's result (`Some`), another job's success (`None`), or the failure, contention told apart from the
/// rest as the watch-sync driver needs it.
pub type JobOutcome = Result<Option<SyncResult>, WatchSyncError>;
