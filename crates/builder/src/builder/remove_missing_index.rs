use std::path::Path;

use super::hold_key::HoldKey;
use super::release_hold::release_hold;
use super::removal_refusal::removal_refusal;
use super::service_shared::ServiceShared;
use crate::registry::{registered_project_of, settle_project_if_unchanged, RecordSettlement};
use ::store::location::RemovalReport;
use ::watch_sync::WatchSyncError;

pub(super) fn remove_missing_index(
    shared: &ServiceShared,
    root: &Path,
    key: &HoldKey,
) -> Result<RemovalReport, WatchSyncError> {
    if let Some(refusal) = removal_refusal(shared, root, key, release_hold(shared, key, true)) {
        return Err(refusal);
    }
    let state_dir = &shared.options.state_dir;
    if let Some(record) = registered_project_of(state_dir, root).filter(|_| key.folder.is_none()) {
        settle_project_if_unchanged(state_dir, &record, || Ok(RecordSettlement::Remove))
            .map_err(|e| WatchSyncError::Failed(format!("could not remove the index of {}: {e}", key.root)))?;
    }
    Ok(RemovalReport::default())
}
