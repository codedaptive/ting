use std::path::Path;
use std::time::{Duration, Instant};

use super::await_job_until::await_job_until;
use super::await_registered_job::DEADLINE_PASSED;
use super::gone_layer_failure::gone_layer_failure;
use super::hold_key::HoldKey;
use super::queue_catch_up::queue_catch_up;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::state_guard::StateGuard;
use super::sync_hold::SyncHold;
use super::wait_for_opening::wait_for_opening;
use super::CatchUpOutcome;
use ::watch_sync::WatchSyncError;

pub(super) fn catch_up_layer(
    shared: &ServiceShared,
    root: &str,
    timeout: Duration,
    folder: Option<&str>,
) -> Result<CatchUpOutcome, WatchSyncError> {
    let deadline = Instant::now().checked_add(timeout);
    let key = HoldKey::of(Path::new(root), folder);
    if let Some(message) = gone_layer_failure(shared, &key) {
        return Err(WatchSyncError::Failed(message));
    }
    let mut state = shared.lock();
    let mut checked_generation = None;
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
                state = wait_for_opening(shared, state, &key, &mut checked_generation, left)?;
                if left == Some(Duration::ZERO) {
                    return Ok(CatchUpOutcome::TimedOut);
                }
            }
        }
    };
    let id = queue_catch_up(&mut state, &key)?;
    shared.notify();
    follow_catch_up(shared, state, root, &key, generation, id, deadline)
}

fn follow_catch_up<'a>(
    shared: &'a ServiceShared,
    state: StateGuard<'a>,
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
        Err(WatchSyncError::Failed(why)) if why == DEADLINE_PASSED => Ok(CatchUpOutcome::TimedOut),
        Err(WatchSyncError::LockUnavailable(_)) => {
            Err(WatchSyncError::Failed(format!("the catch-up of {root} met another writer's lock and was not retried")))
        }
        Err(e) => Err(e),
    }
}

fn cut_short(error: WatchSyncError, state: &ServiceState, root: &str) -> WatchSyncError {
    match error {
        WatchSyncError::LockUnavailable(_) if state.stopping => WatchSyncError::Failed("the index builder is stopping".into()),
        WatchSyncError::LockUnavailable(_) => WatchSyncError::Failed(format!("{root} was released by the index builder")),
        other => other,
    }
}
