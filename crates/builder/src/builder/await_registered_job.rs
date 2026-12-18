use std::sync::MutexGuard;
use std::time::{Duration, Instant};

use super::job_outcome::JobOutcome;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use ::watch_sync::WatchSyncError;

pub(super) const DEADLINE_PASSED: &str = "the wait for the job outlasted its deadline";

const RECHECK: Duration = Duration::from_secs(1);

pub(super) fn await_registered_job<'a>(
    shared: &'a ServiceShared,
    mut state: MutexGuard<'a, ServiceState>,
    id: &str,
    deadline: Option<Instant>,
    abandon: &dyn Fn(&ServiceState) -> Option<String>,
) -> (MutexGuard<'a, ServiceState>, JobOutcome) {
    let mut current = id.to_string();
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
