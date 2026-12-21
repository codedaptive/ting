use super::hold_key::HoldKey;
use super::opens_hold::opens_hold;
use super::service_state::ServiceState;
use super::sync_hold::SyncHold;
use crate::{JobKind, QueuedJob};

pub(super) fn queue_follow_up_sync(state: &mut ServiceState, job: &QueuedJob) -> Option<String> {
    if state.sync_waiters.is_empty() {
        return None;
    }
    let key = HoldKey { root: job.root.clone(), folder: job.folder.clone() };
    if !opens_hold(job, &key)
        || *state.sync_waiters.get(&key)? == 0
        || !matches!(SyncHold::of(state.holds.get(&key), state.stopping), SyncHold::Sync { .. })
        || state.queued_sync(&key).is_some()
    {
        return None;
    }
    state.queue.enqueue(JobKind::Sync, &key.root, key.folder.as_deref(), &[])
        .err()
        .map(|error| format!("builder queue: {error}"))
}
