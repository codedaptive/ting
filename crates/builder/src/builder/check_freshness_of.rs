use std::path::Path;
use std::sync::atomic::Ordering;

use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use super::store_use::StoreUse;
use super::OverCeiling;
use crate::{FreshnessCheck, JobKind};
use ::index::INDEXED_AT_COMMIT_KEY;
use ::repo_state::Vcs;
use ::watch_sync::WatchSyncError;

pub(super) fn check_freshness_of(
    shared: &ServiceShared,
    key: &HoldKey,
    vcs: &dyn Vcs,
) -> Result<FreshnessCheck, WatchSyncError> {
    let store = StoreUse::take(shared, key, "a freshness check").ok_or_else(|| not_held(key))?;
    if shared.lock().stopping {
        return Err(not_held(key));
    }
    let recorded = store.own_metadata(INDEXED_AT_COMMIT_KEY)
        .map_err(|error| WatchSyncError::Failed(error.to_string()))?
        .filter(|head| !head.is_empty());
    if recorded == current_head(shared, key, vcs)? {
        return Ok(FreshnessCheck::Current);
    }
    if let Some(levels) = ::repo_state::lineage_over_ceiling(vcs, Path::new(&key.root)) {
        return Err(WatchSyncError::Failed(OverCeiling { root: key.root.clone(), levels }.message()));
    }
    shared.lock().queue.enqueue(JobKind::Sync, &key.root, key.folder.as_deref(), &[])
        .map_err(|error| WatchSyncError::Failed(error.to_string()))?;
    shared.notify();
    Ok(FreshnessCheck::SyncQueued)
}

fn current_head(shared: &ServiceShared, key: &HoldKey, vcs: &dyn Vcs) -> Result<Option<String>, WatchSyncError> {
    {
        let state = shared.lock();
        let hold = state.holds.get(key).ok_or_else(|| not_held(key))?;
        let watched = !hold.watch_stale && hold.lineage.as_ref().is_some_and(|watch| watch.is_watching());
        if watched && !hold.head_moved.swap(false, Ordering::SeqCst) {
            return Ok(hold.last_head.clone());
        }
    }
    let revision = vcs.revision(Path::new(&key.root));
    let mut state = shared.lock();
    let hold = state.holds.get_mut(key).ok_or_else(|| not_held(key))?;
    if revision.is_err() {
        hold.head_moved.store(true, Ordering::SeqCst);
    }
    hold.last_head = revision.ok().map(|head| head.0).filter(|head| !head.is_empty());
    Ok(hold.last_head.clone())
}

fn not_held(key: &HoldKey) -> WatchSyncError {
    WatchSyncError::NotHeld(format!("{} is not held by the index builder", key.root))
}
