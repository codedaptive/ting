use std::path::Path;

use super::gone_layer_failure::gone_layer_failure;
use super::hold_key::HoldKey;
use super::queue_catch_up::queue_catch_up;
use super::request_layer_build::request_layer_build;
use super::service_shared::ServiceShared;
use crate::registry::{project_layer_of, ProjectKind};
use super::sync_hold::SyncHold;
use ::watch_sync::WatchSyncError;

pub(super) fn catch_up_start(shared: &ServiceShared, root: &str, folder: Option<&str>) -> Result<(), WatchSyncError> {
    let key = HoldKey::of(Path::new(root), folder);
    if let Some(message) = gone_layer_failure(shared, &key) {
        return Err(WatchSyncError::Failed(message));
    }
    let mut state = shared.lock();
    if state.stopping {
        return Err(WatchSyncError::Failed("the index builder is stopping".into()));
    }
    match SyncHold::of(state.holds.get(&key), state.stopping) {
        SyncHold::Sync { .. } => {
            queue_catch_up(&mut state, &key)?;
        }
        SyncHold::Wait => return Ok(()),
        SyncHold::Foreign => return Err(WatchSyncError::LockUnavailable(format!("{root} is written by another process"))),
        SyncHold::NotHeld => {
            drop(state);
            let layer = project_layer_of(&shared.options.state_dir, Path::new(&key.root));
            if !layer.is_some_and(|layer| layer.kind == ProjectKind::Overlay) {
                return Err(WatchSyncError::NotHeld(format!("{root} is not held by the index builder")));
            }
            request_layer_build(&mut shared.lock(), &key).map_err(WatchSyncError::Failed)?;
        }
    }
    shared.notify();
    Ok(())
}
