use super::hold_key::HoldKey;
use super::opens_hold::opens_hold;
use super::service_state::ServiceState;
use super::sync_hold::SyncHold;
use crate::QueuedJob;

pub(super) fn queue_follow_ups(state: &mut ServiceState, job: &QueuedJob, key: &HoldKey, notes: &mut Vec<String>) {
    if !opens_hold(job, key) || !matches!(SyncHold::of(state.holds.get(key), state.stopping), SyncHold::Sync { .. }) {
        return;
    }
    let Some(mut waiters) = state.follow_ups.remove(key) else { return };
    for (follow_up, queued) in waiters.values_mut() {
        if queued.is_some() {
            continue;
        }
        match follow_up.enqueue(state, key) {
            Ok(id) => {
                state.queue.ask_job(&id);
                *state.waiters.entry(id.clone()).or_default() += 1;
                *queued = Some(id);
            }
            Err(error) => notes.push(format!("builder queue: {}", error.message())),
        }
    }
    state.follow_ups.insert(key.clone(), waiters);
}
