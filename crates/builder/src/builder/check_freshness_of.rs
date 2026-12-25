use std::path::Path;

use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use super::store_use::StoreUse;
use crate::{FreshnessCheck, JobKind};
use ::index::INDEXED_AT_COMMIT_KEY;
use ::repo_state::Vcs;
use ::watch_sync::WatchSyncError;

pub(super) fn check_freshness_of(
    shared: &ServiceShared,
    key: &HoldKey,
    vcs: &dyn Vcs,
) -> Result<FreshnessCheck, WatchSyncError> {
    let not_held = || WatchSyncError::NotHeld(format!("{} is not held by the index builder", key.root));
    let store = StoreUse::take(shared, key, "a freshness check").ok_or_else(not_held)?;
    if shared.lock().stopping {
        return Err(not_held());
    }
    let recorded = store.own_metadata(INDEXED_AT_COMMIT_KEY)
        .map_err(|error| WatchSyncError::Failed(error.to_string()))?
        .filter(|head| !head.is_empty());
    let now = vcs.revision(Path::new(&key.root)).ok().map(|head| head.0).filter(|head| !head.is_empty());
    if recorded == now {
        return Ok(FreshnessCheck::Current);
    }
    shared.lock().queue.enqueue(JobKind::Sync, &key.root, key.folder.as_deref(), &[])
        .map_err(|error| WatchSyncError::Failed(error.to_string()))?;
    shared.notify();
    Ok(FreshnessCheck::SyncQueued)
}
