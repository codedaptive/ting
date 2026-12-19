use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use crate::{JobKind, QueuedJob};
use ::watch_sync::WatchSyncError;

pub(super) fn await_layer_open(shared: &ServiceShared, key: &HoldKey) -> Result<(), WatchSyncError> {
    let opens = |job: &QueuedJob| {
        job.kind == JobKind::Open && job.root == key.root && job.folder == key.folder
    };
    let mut state = shared.lock();
    while !state.stopping && state.queue.state().running.iter().any(opens) {
        state = shared.changed.wait(state).unwrap_or_else(|e| e.into_inner());
    }
    if !state.stopping && state.queue.find_waiting(opens).is_none() {
        return Ok(());
    }
    Err(WatchSyncError::NotHeld(format!("{} is not held by the index builder", key.root)))
}
