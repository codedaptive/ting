use std::collections::HashSet;
use std::path::Path;

use super::await_sync_work::await_sync_work;
use super::guard_paths::guard_paths;
use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use super::sync_hold::SyncHold;
use super::wait_for_opening::wait_for_opening;
use super::{PathsSync, RefusalReason, RefusedPath};
use crate::JobKind;
use ::watch_sync::WatchSyncError;

pub(super) fn sync_paths_root(
    shared: &ServiceShared,
    root: &str,
    paths: &[String],
    folder: Option<&str>,
) -> Result<PathsSync, WatchSyncError> {
    let key = HoldKey::of(Path::new(root), folder);
    let mut state = shared.lock();
    let mut checked_generation = None;
    loop {
        match SyncHold::of(state.holds.get(&key), state.stopping) {
            SyncHold::Sync => break,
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
    }
    drop(state);
    let (accepted, refused) = guard_paths(Path::new(&key.root), paths, key.folder.as_deref());
    if accepted.is_empty() {
        return Ok(PathsSync { accepted, refused, changed: 0 });
    }
    let mut state = shared.lock();
    match SyncHold::of(state.holds.get(&key), state.stopping) {
        SyncHold::NotHeld => {
            return Err(WatchSyncError::NotHeld(format!("{root} is not held by the index builder")));
        }
        SyncHold::Foreign => {
            return Err(WatchSyncError::LockUnavailable(format!("{root} is written by another process")));
        }
        SyncHold::Sync | SyncHold::Wait => {}
    }
    let id = state
        .queue
        .enqueue(JobKind::WatchSync, &key.root, key.folder.as_deref(), &accepted)
        .map_err(|e| WatchSyncError::Failed(e.to_string()))?;
    shared.notify();
    let (state, outcome) =
        await_sync_work(shared, state, &key, &id, JobKind::WatchSync, &accepted, None);
    drop(state);
    let result = outcome?
        .ok_or_else(|| WatchSyncError::Failed("the watch-sync job gave no result".into()))?;
    Ok(finish_paths(
        accepted,
        refused,
        &result.not_read,
        result.added.len() + result.modified.len() + result.removed.len(),
    ))
}

pub(super) fn finish_paths(
    accepted: Vec<String>,
    mut refused: Vec<RefusedPath>,
    not_read: &[String],
    changed: usize,
) -> PathsSync {
    if not_read.is_empty() {
        return PathsSync { accepted, refused, changed };
    }
    let unread: HashSet<&str> = not_read.iter().map(String::as_str).collect();
    let accepted = accepted
        .into_iter()
        .filter_map(|path| {
            if unread.contains(path.as_str()) {
                refused.push(RefusedPath { path, reason: RefusalReason::NotRead });
                None
            } else {
                Some(path)
            }
        })
        .collect();
    PathsSync { accepted, refused, changed }
}
