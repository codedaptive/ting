use crate::guard_paths::guard_paths;
use builder_holds::{await_job, HoldKey, ServiceShared, ServiceState, SyncHold};
use tool_protocol::PathsSync;
use builder_queue::JobKind;
use index_sync::SyncResult;
use std::path::Path;
use std::time::Duration;
use watch_sync_errors::WatchSyncError;

/// How long the wait for an open sleeps between rechecks when nothing is announced (every change is announced).
const RECHECK: Duration = Duration::from_secs(1);

/// Syncs the held index of `root` in `folder` as a `sync` job and returns its `SyncResult`. Calls for one root while its job waits share
/// that job (the queue coalesces them). A hold still opening is waited for; a root another process owns answers
/// `None`, since that process syncs it. Fails with `NotHeld` when the builder does not hold the root
/// (absent, closed, its open failed, or still opening as the builder stops); with `Failed` when it is released
/// while the job waits or the queue refuses the job; and with the job's own failure (`LockUnavailable` for
/// contention).
pub fn sync_root(
    shared: &ServiceShared,
    root: &str,
    folder: Option<&str>,
) -> Result<Option<SyncResult>, WatchSyncError> {
    let key = HoldKey::of(Path::new(root), folder);
    let mut state = shared.lock();
    let generation = loop {
        match SyncHold::of(state.holds.get(&key), state.stopping) {
            SyncHold::Sync { generation } => break generation,
            SyncHold::Foreign => return Ok(None),
            SyncHold::NotHeld => {
                return Err(WatchSyncError::NotHeld(format!("{root} is not held by the index builder")));
            }
            SyncHold::Wait => state = shared.wait(state, RECHECK),
        }
    };
    let id = state
        .queue
        .enqueue(JobKind::Sync, &key.root, key.folder.as_deref(), &[])
        .map_err(|e| WatchSyncError::Failed(e.to_string()))?;
    shared.notify();
    let abandon = |state: &ServiceState| {
        (!state.is_live(&key, generation)).then(|| format!("{root} was released by the index builder"))
    };
    let (_state, outcome) = await_job(shared, state, &id, &abandon);
    outcome?.ok_or_else(|| WatchSyncError::Failed("the sync job gave no result".into())).map(Some)
}

/// Syncs the named `paths` of the held index of `root` in `folder` as one `watch-sync` job and answers which paths it took, which it
/// refused and why (`guard_paths`), and how many files it added, changed or removed. A hold still opening is waited
/// for. Nothing is queued when no path is accepted, since a `watch-sync` with no paths rescans the whole tree. Fails
/// with `LockUnavailable` for a root another process owns, accepting nothing; with `NotHeld` when the builder does
/// not hold the root (as `sync_root`); with `Failed` when it is released before or while the job waits or the queue
/// refuses the job; and with the job's own failure (`LockUnavailable` for contention).
pub fn sync_paths_root(
    shared: &ServiceShared,
    root: &str,
    paths: &[String],
    folder: Option<&str>,
) -> Result<PathsSync, WatchSyncError> {
    let key = HoldKey::of(Path::new(root), folder);
    let mut state = shared.lock();
    let generation = loop {
        match SyncHold::of(state.holds.get(&key), state.stopping) {
            SyncHold::Sync { generation } => break generation,
            SyncHold::Foreign => {
                return Err(WatchSyncError::LockUnavailable(format!("{root} is written by another process")));
            }
            SyncHold::NotHeld => {
                return Err(WatchSyncError::NotHeld(format!("{root} is not held by the index builder")));
            }
            SyncHold::Wait => state = shared.wait(state, RECHECK),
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
    let abandon = |state: &ServiceState| (!state.is_live(&key, generation)).then(released);
    let (_state, outcome) = await_job(shared, state, &id, &abandon);
    let result = outcome?.ok_or_else(|| WatchSyncError::Failed("the watch-sync job gave no result".into()))?;
    Ok(PathsSync { accepted, refused, changed: result.added.len() + result.modified.len() + result.removed.len() })
}
