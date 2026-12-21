use std::path::Path;

use super::follow_up::FollowUp;
use super::hold_key::HoldKey;
use super::lock_unavailable::lock_unavailable;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::sync_hold::SyncHold;
use super::wait_for_follow_up::wait_for_follow_up;
use crate::folder::lock_path_in;
use ::host_lock::writer::{writer_lock_held_message, WRITER_LOCK_FILE};
use ::index::SyncResult;
use ::watch_sync::WatchSyncError;

pub(super) fn sync_root(shared: &ServiceShared, root: &str, folder: Option<&str>) -> Result<SyncResult, WatchSyncError> {
    let key = HoldKey::of(Path::new(root), folder);
    let mut checked_generation = None;
    let mut state = shared.lock();
    let mut queued = None;
    let generation = loop {
        match SyncHold::of(state.holds.get(&key), state.stopping) {
            SyncHold::Sync { generation } => break generation,
            SyncHold::Foreign => return Err(held_elsewhere(&key)),
            SyncHold::NotHeld => {
                return Err(WatchSyncError::NotHeld(format!("{root} is not held by the index builder")));
            }
            SyncHold::Wait => {
                (state, queued) = wait_for_follow_up(shared, state, &key, &mut checked_generation, None, &FollowUp::Sync)?;
            }
        }
    };
    let abandon = |state: &ServiceState| {
        (!state.is_live(&key, generation)).then(|| format!("{root} was released by the index builder"))
    };
    let (_state, outcome) = FollowUp::Sync.wait(shared, state, &key, queued, None, &abandon)?;
    outcome?.ok_or_else(|| WatchSyncError::Failed("the sync job gave no result".into()))
}

fn held_elsewhere(key: &HoldKey) -> WatchSyncError {
    let (root, folder) = (Path::new(&key.root), key.folder.as_deref());
    lock_unavailable(root, folder).unwrap_or_else(|| {
        WatchSyncError::LockUnavailable(writer_lock_held_message(None, &lock_path_in(root, folder, WRITER_LOCK_FILE)))
    })
}
