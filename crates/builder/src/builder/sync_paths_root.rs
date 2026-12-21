use std::path::Path;

use super::follow_up::FollowUp;
use super::guard_paths::guard_paths;
use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use super::sync_hold::SyncHold;
use super::wait_for_follow_up::wait_for_follow_up;
use super::PathsSync;
use ::watch_sync::WatchSyncError;

pub(super) fn sync_paths_root(
    shared: &ServiceShared,
    root: &str,
    paths: &[String],
    folder: Option<&str>,
) -> Result<PathsSync, WatchSyncError> {
    let key = HoldKey::of(Path::new(root), folder);
    let (accepted, refused) = guard_paths(Path::new(&key.root), paths, key.folder.as_deref());
    let follow_up = FollowUp::WatchSync(accepted.clone());
    let mut state = shared.lock();
    let mut checked_generation = None;
    let mut queued = None;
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
                (state, queued) = wait_for_follow_up(shared, state, &key, &mut checked_generation, None, &follow_up)?;
            }
        }
    };
    if accepted.is_empty() {
        return Ok(PathsSync { accepted, refused, changed: 0 });
    }
    let released = || format!("{root} was released by the index builder");
    let abandon = |state: &super::service_state::ServiceState| (!state.is_live(&key, generation)).then(released);
    let (_state, outcome) = follow_up.wait(shared, state, &key, queued, None, &abandon)?;
    let result = outcome?.ok_or_else(|| WatchSyncError::Failed("the watch-sync job gave no result".into()))?;
    Ok(PathsSync { accepted, refused, changed: result.added.len() + result.modified.len() + result.removed.len() })
}
