use std::path::Path;
use std::time::{Duration, Instant};

use super::await_registered_job::DEADLINE_PASSED;
use super::await_sync_work::await_sync_work;
use super::hold_key::HoldKey;
use super::queue_catch_up::queue_catch_up;
use super::service_shared::ServiceShared;
use super::state_guard::StateGuard;
use super::sync_hold::SyncHold;
use super::wait_for_opening::wait_for_opening;
use super::CatchUpOutcome;
use crate::JobKind;
use ::watch_sync::WatchSyncError;

pub(super) fn catch_up_layer(
    shared: &ServiceShared,
    root: &str,
    timeout: Duration,
    folder: Option<&str>,
) -> Result<CatchUpOutcome, WatchSyncError> {
    let deadline = Instant::now().checked_add(timeout);
    let key = HoldKey::of(Path::new(root), folder);
    let mut state = shared.lock();
    let mut checked_generation = None;
    loop {
        match SyncHold::of(state.holds.get(&key), state.stopping) {
            SyncHold::Sync => break,
            SyncHold::Foreign => {
                return Err(WatchSyncError::LockUnavailable(format!("{root} is written by another process")));
            }
            SyncHold::NotHeld => {
                return Err(WatchSyncError::NotHeld(format!("{root} is not held by the index builder")));
            }
            SyncHold::Wait => {
                let left = deadline.map(|deadline| deadline.saturating_duration_since(Instant::now()));
                state = wait_for_opening(shared, state, &key, &mut checked_generation, left)?;
                if left == Some(Duration::ZERO) {
                    return Ok(CatchUpOutcome::TimedOut);
                }
            }
        }
    }
    let id = queue_catch_up(&mut state, &key)?;
    shared.notify();
    follow_catch_up(shared, state, root, &key, &id, deadline)
}

fn follow_catch_up<'a>(
    shared: &'a ServiceShared,
    state: StateGuard<'a>,
    root: &str,
    key: &HoldKey,
    id: &str,
    deadline: Option<Instant>,
) -> Result<CatchUpOutcome, WatchSyncError> {
    let (state, outcome) = await_sync_work(shared, state, key, id, JobKind::CatchUp, &[], deadline);
    match outcome {
        Ok(_) => Ok(CatchUpOutcome::CaughtUp),
        Err(WatchSyncError::Failed(why)) if why == DEADLINE_PASSED => Ok(CatchUpOutcome::TimedOut),
        Err(WatchSyncError::LockUnavailable(_)) if state.stopping => {
            Err(WatchSyncError::Failed("the index builder is stopping".into()))
        }
        Err(WatchSyncError::LockUnavailable(_)) => Err(WatchSyncError::Failed(format!(
            "the catch-up of {root} met another writer's lock and was not retried"
        ))),
        Err(e) => Err(e),
    }
}
