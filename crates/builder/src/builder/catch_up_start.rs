use std::path::Path;

use super::hold_key::HoldKey;
use super::queue_catch_up::queue_catch_up;
use super::request_layer_build::request_layer_build;
use super::service_shared::ServiceShared;
use crate::registry::own_layer_folder;
use super::sync_hold::SyncHold;
use ::shared::git::default_vcs;
use ::watch_sync::WatchSyncError;

pub(super) fn catch_up_start(shared: &ServiceShared, root: &str, folder: Option<&str>) -> Result<(), WatchSyncError> {
    let key = HoldKey::of(Path::new(root), folder);
    let mut state = shared.lock();
    if state.stopping {
        return Err(WatchSyncError::Failed("the index builder is stopping".into()));
    }
    match SyncHold::of(state.holds.get(&key), state.stopping) {
        SyncHold::Sync => {
            queue_catch_up(&mut state, &key)?;
        }
        SyncHold::Wait => return Ok(()),
        SyncHold::Foreign => return Err(WatchSyncError::LockUnavailable(format!("{root} is written by another process"))),
        SyncHold::NotHeld => {
            drop(state);
            if !own_layer_folder(&default_vcs(), Path::new(&key.root)) {
                return Err(WatchSyncError::NotHeld(format!("{root} is not held by the index builder")));
            }
            request_layer_build(&mut shared.lock(), &key).map_err(WatchSyncError::Failed)?;
        }
    }
    shared.notify();
    Ok(())
}
