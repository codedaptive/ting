use std::path::Path;

use super::hold_key::HoldKey;
use super::release_outcome::ReleaseOutcome;
use super::service_state::ServiceState;
use super::store_use::{SYNC_HOLDER, WATCHER_HOLDER};
use crate::folder::{index_folder, live_holders, lock_path_in};
use ::host_lock::writer::{writer_lock_held_message, WriterLockInfo, WRITER_LOCK_FILE};
use ::store::location::database_path_in;
use ::watch_sync::WatchSyncError;

const WAITED_OUT_BY_RELEASE: [&str; 2] = [SYNC_HOLDER, WATCHER_HOLDER];

pub(super) fn open_index_refusal(
    state: &ServiceState,
    key: &HoldKey,
    root: &Path,
    outcome: Option<&ReleaseOutcome>,
) -> Option<WatchSyncError> {
    if state.stopping {
        return Some(WatchSyncError::Failed("the index builder is stopping".into()));
    }
    let held_by = |holders: &str| {
        let info = WriterLockInfo::stamped(root, holders, 0);
        let pid_path = lock_path_in(root, key.folder.as_deref(), WRITER_LOCK_FILE);
        WatchSyncError::LockUnavailable(writer_lock_held_message(Some(&info), &pid_path))
    };
    let users = state.store_users.get(key).into_iter().flatten().copied();
    let mut holders: Vec<&str> =
        users.filter(|holder| outcome.is_some() || !WAITED_OUT_BY_RELEASE.contains(holder)).collect();
    holders.extend(live_holders(&database_path_in(root, index_folder(key.folder.as_deref()).as_deref())));
    if !holders.is_empty() {
        return Some(held_by(&holders.join(", ")));
    }
    match outcome {
        Some(ReleaseOutcome::CloseFailed(e)) => Some(WatchSyncError::Failed(format!(
            "could not close the index of {}: {e}; nothing was removed",
            root.display()
        ))),
        Some(ReleaseOutcome::StillOpen) => Some(held_by("an unrecorded handle")),
        None | Some(ReleaseOutcome::Closed | ReleaseOutcome::WaitedForOther) => None,
    }
}
