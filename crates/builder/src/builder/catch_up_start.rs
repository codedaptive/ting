use std::path::Path;

use super::hold_key::HoldKey;
use super::queue_catch_up::queue_catch_up;
use super::service_shared::ServiceShared;
use super::sync_hold::SyncHold;
use ::watch_sync::WatchSyncError;

pub(super) fn catch_up_start(shared: &ServiceShared, root: &str, folder: Option<&str>) -> Result<(), WatchSyncError> {
    let key = HoldKey::of(Path::new(root), folder);
    let mut state = shared.lock();
    if state.stopping {
        return Err(WatchSyncError::Failed("the index builder is stopping".into()));
    }
    match SyncHold::of(state.holds.get(&key), state.stopping) {
        SyncHold::Sync { .. } => {
            queue_catch_up(&mut state, &key)?;
            shared.notify();
            Ok(())
        }
        SyncHold::Wait => Ok(()),
        SyncHold::Foreign => Err(WatchSyncError::LockUnavailable(format!("{root} is written by another process"))),
        SyncHold::NotHeld => Err(WatchSyncError::NotHeld(format!("{root} is not held by the index builder"))),
    }
}
