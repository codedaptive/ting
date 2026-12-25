use std::path::Path;

use super::hold_key::HoldKey;
use super::remove_entries_and_record::remove_entries_and_record;
use super::service_shared::ServiceShared;
use crate::folder::index_folder;
use ::store::location::{remove_ting_entries_in, DiskEntryRemoval, RemovalReport};
use ::watch_sync::WatchSyncError;

pub(super) fn remove_index_entries(
    shared: &ServiceShared,
    root: &Path,
    key: &HoldKey,
) -> Result<RemovalReport, WatchSyncError> {
    let data_folder = index_folder(key.folder.as_deref());
    if key.folder.is_some() {
        return Ok(remove_ting_entries_in(&DiskEntryRemoval, root, data_folder.as_deref()));
    }
    remove_entries_and_record(&shared.options.state_dir, root, data_folder.as_deref())
        .map_err(|e| WatchSyncError::Failed(format!("could not remove the index of {}: {e}", key.root)))
}
