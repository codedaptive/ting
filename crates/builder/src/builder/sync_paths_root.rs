use std::path::Path;

use super::await_job::await_job;
use super::guard_paths::guard_paths;
use super::gone_layer_failure::gone_layer_failure;
use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use super::sync_hold::SyncHold;
use super::wait_for_opening::wait_for_opening;
use super::PathsSync;
use crate::JobKind;
use ::watch_sync::WatchSyncError;

pub(super) fn sync_paths_root(
    shared: &ServiceShared,
    root: &str,
    paths: &[String],
    folder: Option<&str>,
) -> Result<PathsSync, WatchSyncError> {
    let key = HoldKey::of(Path::new(root), folder);
    if let Some(message) = gone_layer_failure(shared, &key) {
        return Err(WatchSyncError::Failed(message));
    }
    let mut state = shared.lock();
    let mut checked_generation = None;
    let generation = loop {
        match SyncHold::of(state.holds.get(&key), state.stopping) {
            SyncHold::Sync { generation } => break generation,
            SyncHold::Foreign => {
                return Err(WatchSyncError::LockUnavailable(format!("{root} is written by another process")));
            }
            SyncHold::NotHeld => {
                return Err(WatchSyncError::NotHeld(format!("{root} is not held by the index builder")));
            }
            SyncHold::Wait => {
                state = wait_for_opening(shared, state, &key, &mut checked_generation, None)?;
            }
        }
    };
    drop(state);
    let (accepted, refused) = guard_paths(Path::new(&key.root), paths, key.folder.as_deref());
    if accepted.is_empty() {
        return Ok(PathsSync { accepted, refused, changed: 0 });
    }
    let released = || format!("{root} was released by the index builder");
    let mut state = shared.lock();
    if !state.is_live(&key, generation) {
        return Err(WatchSyncError::Failed(released()));
    }
    let id = state
        .queue
        .enqueue(JobKind::WatchSync, &key.root, key.folder.as_deref(), &accepted)
        .map_err(|e| WatchSyncError::Failed(e.to_string()))?;
    shared.notify();
    let abandon = |state: &super::service_state::ServiceState| (!state.is_live(&key, generation)).then(released);
    let (_state, outcome) = await_job(shared, state, &id, &abandon);
    let result = outcome?.ok_or_else(|| WatchSyncError::Failed("the watch-sync job gave no result".into()))?;
    Ok(PathsSync { accepted, refused, changed: result.added.len() + result.modified.len() + result.removed.len() })
}
