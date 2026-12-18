use std::time::Instant;

use super::client_state::ClientState;
use super::schedule_restart::schedule_restart;
use super::BuilderClientTimings;
use ::watch_sync::WatchSyncError;

pub(super) fn builder_exited(
    state: &mut ClientState,
    generation: u64,
    now: Instant,
    timings: &BuilderClientTimings,
    idle: bool,
) -> bool {
    let Some(child) = state.child.take_if(|child| child.generation == generation) else {
        return false;
    };
    state.up = false;
    state.fresh.clear();
    if idle {
        state.backoff = timings.restart_min;
        if !state.pending.values().any(Option::is_none) {
            return true;
        }
    }
    for answer in state.pending.values_mut().filter(|answer| answer.is_none()) {
        *answer = Some(Err(WatchSyncError::Failed("the index builder exited".into())));
    }
    if idle && !state.stopping {
        state.restart_at = Some(now);
    } else {
        schedule_restart(state, Some(now.saturating_duration_since(child.started_at)), now, timings);
    }
    true
}
