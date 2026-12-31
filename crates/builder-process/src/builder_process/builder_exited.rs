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
        state.restart_at = (!state.stopping && state.pending.values().any(Option::is_none)).then_some(now);
        return true;
    }
    let resent = &state.resend_once;
    for (_, answer) in state.pending.iter_mut().filter(|(id, answer)| answer.is_none() && !resent.contains(*id)) {
        *answer = Some(Err(WatchSyncError::Failed("the index builder exited".into())));
    }
    schedule_restart(state, Some(now.saturating_duration_since(child.started_at)), now, timings);
    true
}
