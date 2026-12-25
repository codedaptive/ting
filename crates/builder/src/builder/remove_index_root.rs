use std::path::Path;

use super::hold_key::HoldKey;
use super::queue_place_of::queue_place_of;
use super::remove_linked_index::remove_linked_index;
use super::remove_missing_index::remove_missing_index;
use super::remove_under_locks::remove_under_locks;
use super::service_shared::ServiceShared;
use super::{IndexRemoval, KeptIndexEntry, QueuePlace, REBUILD_IN_PROGRESS_MESSAGE, UNINIT_STOPPING_MESSAGE};
use crate::folder::{index_folder, is_rebuild_in_progress_in};
use ::shared::git::canonical_path;
use ::store::location::{index_dir_in, RemovalReport};
use ::watch_sync::WatchSyncError;

pub(super) fn remove_index_root(shared: &ServiceShared, root: &str, folder: Option<&str>) -> Result<IndexRemoval, WatchSyncError> {
    let root = canonical_path(Path::new(root));
    let key = HoldKey::of(&root, folder);
    let name = &key.root;
    let folder = key.folder.as_deref();
    if matches!(queue_place_of(shared, name, folder), QueuePlace::Queued { .. }) {
        return Err(WatchSyncError::NotHeld(format!("{name} is queued; the index builder does not hold it yet")));
    }
    let index_dir = index_dir_in(&root, index_folder(folder).as_deref());
    let found = std::fs::symlink_metadata(&index_dir).ok();
    {
        let mut state = shared.lock();
        if state.stopping {
            return Err(WatchSyncError::Failed(UNINIT_STOPPING_MESSAGE.into()));
        }
        if state.building.contains(&key) {
            return Err(WatchSyncError::LockUnavailable(format!("a build of {name} is under way")));
        }
        let linked = found.as_ref().is_some_and(|found| found.is_symlink());
        if !linked && is_rebuild_in_progress_in(&root, folder) {
            return Err(WatchSyncError::LockUnavailable(REBUILD_IN_PROGRESS_MESSAGE.into()));
        }
        state.building.insert(key.clone());
        state.removing.insert(key.clone());
    }
    shared.notify();
    let report = match found {
        None => remove_missing_index(shared, &root, &key).map(|report| (false, report)),
        Some(found) if found.is_symlink() => remove_linked_index(shared, &root, &key).map(|report| (true, report)),
        Some(_) => remove_under_locks(shared, &root, &key, &index_dir),
    };
    let removal = report.and_then(|(removed, report)| index_removal(removed, report, name));
    {
        let mut state = shared.lock();
        state.building.remove(&key);
        state.removing.remove(&key);
    }
    shared.notify();
    removal
}

fn index_removal(removed: bool, mut report: RemovalReport, name: &str) -> Result<IndexRemoval, WatchSyncError> {
    let unlinked = std::mem::take(&mut report.unlinked).iter().map(|path| path.to_string_lossy().into_owned()).collect();
    Ok(IndexRemoval { removed, kept: kept_entries(report, name)?, unlinked })
}

fn kept_entries(report: RemovalReport, name: &str) -> Result<Vec<KeptIndexEntry>, WatchSyncError> {
    if let Some(failure) = report.failure {
        let left: Vec<_> = report.not_removed.iter().map(|path| path.display().to_string()).collect();
        return Err(WatchSyncError::Failed(format!(
            "could not remove the index of {name}: {}: {}; left: {}",
            failure.path.display(),
            failure.message,
            left.join(", ")
        )));
    }
    Ok(report
        .kept
        .into_iter()
        .map(|entry| KeptIndexEntry { path: entry.path.to_string_lossy().into_owned(), reason: entry.reason.into() })
        .collect())
}
