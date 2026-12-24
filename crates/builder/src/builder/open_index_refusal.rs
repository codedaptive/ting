use std::path::Path;

use super::hold_key::HoldKey;
use super::release_outcome::ReleaseOutcome;
use super::service_state::ServiceState;
use crate::folder::lock_path_in;
use ::host_lock::writer::{writer_lock_held_message, WriterLockInfo, WRITER_LOCK_FILE};
use ::watch_sync::WatchSyncError;

pub(super) fn open_index_refusal(
    state: &ServiceState,
    key: &HoldKey,
    root: &Path,
    outcome: &ReleaseOutcome,
) -> Option<WatchSyncError> {
    if state.stopping {
        return Some(WatchSyncError::Failed("the index builder is stopping".into()));
    }
    let held_by = |holders: &str| {
        let info = WriterLockInfo::stamped(root, holders, 0);
        let pid_path = lock_path_in(root, key.folder.as_deref(), WRITER_LOCK_FILE);
        WatchSyncError::LockUnavailable(writer_lock_held_message(Some(&info), &pid_path))
    };
    if let Some(users) = state.store_users.get(key).filter(|users| !users.is_empty()) {
        return Some(held_by(&users.join(", ")));
    }
    match outcome {
        ReleaseOutcome::CloseFailed(e) => Some(WatchSyncError::Failed(format!(
            "could not close the index of {}: {e}; nothing was removed",
            root.display()
        ))),
        ReleaseOutcome::StillOpen => Some(held_by("an unrecorded handle")),
        ReleaseOutcome::Closed | ReleaseOutcome::WaitedForOther => None,
    }
}
