use std::path::Path;

use super::hold_key::HoldKey;
use super::release_end::ReleaseEnd;
use super::service_shared::ServiceShared;
use super::UNINIT_STOPPING_MESSAGE;
use crate::folder::lock_path_in;
use ::host_lock::writer::{writer_lock_held_message, WriterLockInfo, WRITER_LOCK_FILE};
use ::watch_sync::WatchSyncError;

pub(super) fn removal_refusal(
    shared: &ServiceShared,
    root: &Path,
    key: &HoldKey,
    end: ReleaseEnd,
) -> Option<WatchSyncError> {
    let holders = shared.lock().store_users.get(key).map(|users| users.join(", "));
    match (end, holders) {
        (ReleaseEnd::Stopping, _) => Some(WatchSyncError::Failed(UNINIT_STOPPING_MESSAGE.into())),
        (ReleaseEnd::CloseFailed(message), _) => Some(WatchSyncError::Failed(format!(
            "could not close the index of {}: {message}; uninit removed nothing",
            key.root
        ))),
        (ReleaseEnd::Closed | ReleaseEnd::AfterOtherRelease, None) => None,
        (ReleaseEnd::Closed | ReleaseEnd::AfterOtherRelease | ReleaseEnd::StillOpen, holders) => {
            let holder = holders.as_deref().unwrap_or("an untracked reader in the index builder");
            Some(WatchSyncError::LockUnavailable(writer_lock_held_message(
                Some(&WriterLockInfo::stamped(root, holder, 0)),
                &lock_path_in(root, key.folder.as_deref(), WRITER_LOCK_FILE),
            )))
        }
    }
}
