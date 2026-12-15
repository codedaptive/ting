use crate::options::BuilderClientTimings;
use crate::spawn_builder::spawn_builder;
use crate::state::{ClientShared, ClientState};
use std::sync::{Arc, MutexGuard};
use std::time::{Duration, Instant};
use watch_sync_errors::WatchSyncError;

/// The fork's `onExit` for the child of `generation`; false (nothing changed) when that is not the current child,
/// whose exit was already handled. The builder is down; the freshness it pushed is stale (the next one pushes its
/// own); every request still waiting fails with "the index builder exited"; and, unless the client stops, the next
/// builder is scheduled (`schedule_restart`, the run's length deciding the backoff).
pub(crate) fn builder_exited(
    state: &mut ClientState,
    generation: u64,
    now: Instant,
    timings: &BuilderClientTimings,
) -> bool {
    let Some(child) = state.child.take_if(|child| child.generation == generation) else {
        return false;
    };
    state.up = false;
    state.fresh.clear();
    for answer in state.pending.values_mut().filter(|answer| answer.is_none()) {
        *answer = Some(Err(WatchSyncError::Failed("the index builder exited".into())));
    }
    schedule_restart(state, Some(now.saturating_duration_since(child.started_at)), now, timings);
    true
}

/// The fork's `scheduleRestart`: the next builder starts after the current backoff, which then doubles up to
/// `restart_max`. A builder that ran `stable_run` or longer (`ran_for`; `None` for one that never started) puts the
/// backoff back to `restart_min` first. Nothing is scheduled while the client stops or a restart is already set.
pub(crate) fn schedule_restart(
    state: &mut ClientState,
    ran_for: Option<Duration>,
    now: Instant,
    timings: &BuilderClientTimings,
) {
    if state.stopping || state.restart_at.is_some() {
        return;
    }
    if ran_for.is_some_and(|ran| ran >= timings.stable_run) {
        state.backoff = timings.restart_min;
    }
    let delay = state.backoff;
    state.backoff = (delay * 2).min(timings.restart_max);
    state.restart_at = Some(now + delay);
}

/// How long the supervisor sleeps with nothing scheduled: every change is announced, so this only bounds a missed
/// wake-up.
const IDLE_RECHECK: Duration = Duration::from_secs(1);

/// The restart timer of the fork's client, as a thread: while no builder runs and a restart is scheduled, waits until
/// it is due and starts the builder (`spawn_builder`); returns once the client stops.
pub(crate) fn supervise(shared: Arc<ClientShared>) {
    let mut state = shared.lock();
    loop {
        if state.stopping {
            return;
        }
        let wait = match state.restart_at {
            Some(at) if state.child.is_none() => {
                let now = Instant::now();
                if now >= at {
                    state.restart_at = None;
                    spawn_builder(&shared, &mut state);
                    drop(state);
                    shared.notify();
                    state = shared.lock();
                    continue;
                }
                at - now
            }
            _ => IDLE_RECHECK,
        };
        state = shared.wait(state, wait);
    }
}

/// The fork's `whenUp`: true once the builder has said `ready`; false when the client stops or `wait` passes first.
/// The lock is released while waiting and held again on return.
pub(crate) fn when_up<'a>(
    shared: &'a ClientShared,
    mut state: MutexGuard<'a, ClientState>,
    wait: Duration,
) -> (MutexGuard<'a, ClientState>, bool) {
    let deadline = Instant::now() + wait;
    loop {
        if state.up {
            return (state, true);
        }
        let now = Instant::now();
        if state.stopping || now >= deadline {
            return (state, false);
        }
        state = shared.wait(state, deadline - now);
    }
}

/// Run the restart timer over successive child lifetimes without sleeping or spawning a child.
#[cfg(feature = "test-support")]
pub fn restart_delays(timings: &BuilderClientTimings, runs: &[Duration]) -> Vec<Duration> {
    let mut state = ClientState::new(timings.restart_min);
    let now = Instant::now();
    runs.iter()
        .map(|&ran| {
            schedule_restart(&mut state, Some(ran), now, timings);
            state.restart_at.take().unwrap() - now
        })
        .collect()
}
