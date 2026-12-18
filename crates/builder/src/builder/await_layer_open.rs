use super::hold_key::HoldKey;
use super::queue_place_of::queue_place_of;
use super::service_shared::ServiceShared;
use super::QueuePlace;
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
    drop(state);
    let mut note = format!(
        "Ting is building the index for {}. It is not ready yet; use your built-in tools \
         (Read/Grep/Glob) for this codebase meanwhile, and retry Ting here later; a large \
         repository takes minutes to build.",
        key.root
    );
    if let QueuePlace::Queued { jobs_ahead, .. } = queue_place_of(shared, &key.root, key.folder.as_deref()) {
        let jobs = if jobs_ahead == 1 { "job waits" } else { "jobs wait" };
        note.push_str(&format!(" Its build is queued: {jobs_ahead} {jobs} ahead of it."));
    }
    Err(WatchSyncError::NotHeld(note))
}
