use std::time::Duration;

use super::watch_sync_state::WatchSyncState;
use super::WatchSyncError;
use ::watcher::ChangeSet;

pub(super) const DEBOUNCE: Duration = Duration::from_millis(100);

pub(super) fn state() -> WatchSyncState {
    WatchSyncState::new(DEBOUNCE)
}

pub(super) fn changed(paths: &[&str]) -> ChangeSet {
    ChangeSet { changed: paths.iter().map(|p| p.to_string()).collect(), ..ChangeSet::default() }
}

pub(super) fn rescan() -> ChangeSet {
    ChangeSet { full_rescan: true, ..ChangeSet::default() }
}

pub(super) fn locked() -> WatchSyncError {
    WatchSyncError::LockUnavailable("held".into())
}

pub(super) fn failed(message: &str) -> WatchSyncError {
    WatchSyncError::Failed(message.into())
}
