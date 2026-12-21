use std::time::{Duration, Instant};

use super::await_registered_job::await_registered_job;
use super::follow_up::FollowUp;
use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::state_guard::StateGuard;
use super::sync_hold::SyncHold;
use super::wait_for_opening::wait_for_opening;
use ::watch_sync::WatchSyncError;

pub(super) fn wait_for_follow_up<'a>(
    shared: &'a ServiceShared,
    mut state: StateGuard<'a>,
    key: &HoldKey,
    checked_generation: &mut Option<u64>,
    remaining: Option<Duration>,
    follow_up: &FollowUp,
) -> Result<(StateGuard<'a>, Option<String>), WatchSyncError> {
    if matches!(follow_up, FollowUp::WatchSync(paths) if paths.is_empty()) {
        return wait_for_opening(shared, state, key, checked_generation, remaining).map(|state| (state, None));
    }
    let token = state.next_waiter;
    state.next_waiter += 1;
    state.follow_ups.entry(key.clone()).or_default().insert(token, (follow_up.clone(), None));
    let result = wait_for_opening(shared, state, key, checked_generation, remaining);
    let (mut state, error) = match result {
        Ok(state) => (state, None),
        Err(error) => (shared.lock(), Some(error)),
    };
    let queued = take_waiter(&mut state, key, token);
    if error.is_none() && matches!(SyncHold::of(state.holds.get(key), state.stopping), SyncHold::Sync { .. }) {
        return Ok((state, queued));
    }
    if let Some(id) = queued {
        (state, _) = await_registered_job(shared, state, &id, Some(Instant::now()), &|_| None);
    }
    match error {
        Some(error) => Err(error),
        None => Ok((state, None)),
    }
}

fn take_waiter(state: &mut ServiceState, key: &HoldKey, token: u64) -> Option<String> {
    let waiters = state.follow_ups.get_mut(key)?;
    let (_, queued) = waiters.remove(&token)?;
    if waiters.is_empty() {
        state.follow_ups.remove(key);
    }
    queued
}
