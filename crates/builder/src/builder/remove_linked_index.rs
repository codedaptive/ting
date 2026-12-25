use std::path::Path;

use super::hold_key::HoldKey;
use super::release_hold::release_hold;
use super::removal_refusal::removal_refusal;
use super::remove_index_entries::remove_index_entries;
use super::service_shared::ServiceShared;
use crate::folder::release_writer_lock_in;
use ::host_lock::writer::WRITER_LOCK_FILE;
use ::store::location::RemovalReport;
use ::watch_sync::WatchSyncError;

pub(super) fn remove_linked_index(
    shared: &ServiceShared,
    root: &Path,
    key: &HoldKey,
) -> Result<RemovalReport, WatchSyncError> {
    if let Some(refusal) = removal_refusal(shared, root, key, release_hold(shared, key, false)) {
        return Err(refusal);
    }
    release_writer_lock_in(root, key.folder.as_deref(), WRITER_LOCK_FILE);
    remove_index_entries(shared, root, key)
}
