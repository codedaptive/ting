use std::path::Path;
use std::sync::MutexGuard;
use std::time::{Duration, Instant};

use super::await_job_until::await_job_until;
use super::await_registered_job::DEADLINE_PASSED;
use super::hold_key::HoldKey;
use super::queue_catch_up::queue_catch_up;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::sync_hold::SyncHold;
use super::CatchUpOutcome;
use ::watch_sync::WatchSyncError;

/// How long the wait for an open sleeps between rechecks when nothing is announced (every change is announced).
const RECHECK: Duration = Duration::from_secs(1);

pub(super) fn catch_up_layer(
    shared: &ServiceShared,
    root: &str,
    timeout: Duration,
    folder: Option<&str>,
) -> Result<CatchUpOutcome, WatchSyncError> {
    let deadline = Instant::now().checked_add(timeout);
    let key = HoldKey::of(Path::new(root), folder);
    let mut state = shared.lock();
    let generation = loop {
        match SyncHold::of(state.holds.get(&key), state.stopping) {
            SyncHold::Sync { generation } => break generation,
            SyncHold::Foreign => {
                return Err(WatchSyncError::LockUnavailable(format!("{root} is written by another process")));
            }
            SyncHold::NotHeld => {
                return Err(WatchSyncError::NotHeld(format!("{root} is not held by the index builder")));
            }
            SyncHold::Wait => {
                let left = deadline.map(|deadline| deadline.saturating_duration_since(Instant::now()));
                if left == Some(Duration::ZERO) {
                    return Ok(CatchUpOutcome::TimedOut);
                }
                state = shared.wait(state, left.map_or(RECHECK, |left| left.min(RECHECK)));
            }
        }
    };
    let id = queue_catch_up(&mut state, &key)?;
    shared.notify();
    follow_catch_up(shared, state, root, &key, generation, id, deadline)
}

/// Waits for catch-up `id` of the held `root` until `deadline`, following each retry the queue gives a contended job
/// under the same deadline (`await_job_until`); the guard is the one `id` was queued under, so no outcome is missed.
fn follow_catch_up<'a>(
    shared: &'a ServiceShared,
    state: MutexGuard<'a, ServiceState>,
    root: &str,
    key: &HoldKey,
    generation: u64,
    id: String,
    deadline: Option<Instant>,
) -> Result<CatchUpOutcome, WatchSyncError> {
    let abandon = |state: &ServiceState| {
        (!state.is_live(key, generation)).then(|| format!("{root} was released by the index builder"))
    };
    let (state, outcome) = await_job_until(shared, state, &id, deadline, &abandon);
    match outcome {
        Ok(_) => Ok(CatchUpOutcome::CaughtUp),
        Err(e) if !state.is_live(key, generation) => Err(cut_short(e, &state, root)),
        // No outcome by the deadline: the job or its retry is still waiting, running or written unclaimed.
        Err(WatchSyncError::Failed(why)) if why == DEADLINE_PASSED => Ok(CatchUpOutcome::TimedOut),
        Err(WatchSyncError::LockUnavailable(_)) => {
            Err(WatchSyncError::Failed(format!("the catch-up of {root} met another writer's lock and was not retried")))
        }
        Err(e) => Err(e),
    }
}

/// The answer for a wait the hold's release or the service's stop ended: a contention recorded meanwhile is the stop
/// or the release (`Failed`), since the lock was contended, not unavailable for good; any other failure is kept.
fn cut_short(error: WatchSyncError, state: &ServiceState, root: &str) -> WatchSyncError {
    match error {
        WatchSyncError::LockUnavailable(_) if state.stopping => WatchSyncError::Failed("the index builder is stopping".into()),
        WatchSyncError::LockUnavailable(_) => WatchSyncError::Failed(format!("{root} was released by the index builder")),
        other => other,
    }
}
