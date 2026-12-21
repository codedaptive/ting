use std::path::Path;

use super::await_job::await_job;
use super::gone_layer_failure::gone_layer_failure;
use super::hold_key::HoldKey;
use super::lock_unavailable::lock_unavailable;
use super::service_shared::ServiceShared;
use super::sync_hold::SyncHold;
use super::wait_for_opening::wait_for_opening;
use crate::folder::lock_path_in;
use crate::JobKind;
use ::host_lock::writer::{writer_lock_held_message, WRITER_LOCK_FILE};
use ::index::SyncResult;
use ::watch_sync::WatchSyncError;

pub(super) fn sync_root(shared: &ServiceShared, root: &str, folder: Option<&str>) -> Result<SyncResult, WatchSyncError> {
    let key = HoldKey::of(Path::new(root), folder);
    if let Some(message) = gone_layer_failure(shared, &key) {
        return Err(WatchSyncError::Failed(message));
    }
    let mut checked_generation = None;
    let mut state = shared.lock();
    let generation = loop {
        match SyncHold::of(state.holds.get(&key), state.stopping) {
            SyncHold::Sync { generation } => break generation,
            SyncHold::Foreign => return Err(held_elsewhere(&key)),
            SyncHold::NotHeld => {
                return Err(WatchSyncError::NotHeld(format!("{root} is not held by the index builder")));
            }
            SyncHold::Wait => {
                state = wait_for_opening(shared, state, &key, &mut checked_generation, None)?;
            }
        }
    };
    let id = state.queue.enqueue(JobKind::Sync, &key.root, key.folder.as_deref(), &[]).map_err(|e| WatchSyncError::Failed(e.to_string()))?;
    shared.notify();
    let abandon = |state: &super::service_state::ServiceState| {
        (!state.is_live(&key, generation)).then(|| format!("{root} was released by the index builder"))
    };
    let (_state, outcome) = await_job(shared, state, &id, &abandon);
    outcome?.ok_or_else(|| WatchSyncError::Failed("the sync job gave no result".into()))
}

fn held_elsewhere(key: &HoldKey) -> WatchSyncError {
    let (root, folder) = (Path::new(&key.root), key.folder.as_deref());
    lock_unavailable(root, folder).unwrap_or_else(|| {
        WatchSyncError::LockUnavailable(writer_lock_held_message(None, &lock_path_in(root, folder, WRITER_LOCK_FILE)))
    })
}
