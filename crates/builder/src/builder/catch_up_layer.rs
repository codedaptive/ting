use std::path::Path;
use std::time::{Duration, Instant};

use super::follow_up::FollowUp;
use super::await_registered_job::DEADLINE_PASSED;
use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::state_guard::StateGuard;
use super::sync_hold::SyncHold;
use super::wait_for_follow_up::wait_for_follow_up;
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
    let mut state = shared.lock();
    let mut checked_generation = None;
    let mut queued = None;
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
                (state, queued) = wait_for_follow_up(
                    shared, state, &key, &mut checked_generation, left, &FollowUp::CatchUp,
                )?;
                if left == Some(Duration::ZERO) {
                    return Ok(CatchUpOutcome::TimedOut);
                }
            }
        }
    };
    follow_catch_up(shared, state, root, &key, generation, queued, deadline)
}

fn follow_catch_up<'a>(
    shared: &'a ServiceShared,
    state: StateGuard<'a>,
    root: &str,
    key: &HoldKey,
    generation: u64,
    queued: Option<String>,
    deadline: Option<Instant>,
) -> Result<CatchUpOutcome, WatchSyncError> {
    let abandon = |state: &ServiceState| {
        (!state.is_live(key, generation)).then(|| format!("{root} was released by the index builder"))
    };
    let (state, outcome) = FollowUp::CatchUp.wait(shared, state, key, queued, deadline, &abandon)?;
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
