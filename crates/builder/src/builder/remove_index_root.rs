use std::path::Path;

use super::hold_key::HoldKey;
use super::queue_place_of::queue_place_of;
use super::remove_under_locks::remove_under_locks;
use super::service_shared::ServiceShared;
use super::{IndexRemoval, KeptIndexEntry, QueuePlace, REBUILD_IN_PROGRESS_MESSAGE};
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
    let existed = std::fs::symlink_metadata(index_dir_in(&root, index_folder(folder).as_deref())).is_ok();
    {
        let mut state = shared.lock();
        if state.stopping {
            return Err(WatchSyncError::Failed("the index builder is stopping".into()));
        }
        if state.building.contains(&key) {
            return Err(WatchSyncError::LockUnavailable(format!("a build of {name} is under way")));
        }
        if is_rebuild_in_progress_in(&root, folder) {
            return Err(WatchSyncError::LockUnavailable(REBUILD_IN_PROGRESS_MESSAGE.into()));
        }
        state.building.insert(key.clone());
    }
    shared.notify();
    let removal = remove_under_locks(shared, &root, &key, existed)
        .and_then(|report| kept_entries(report, name))
        .map(|kept| IndexRemoval { removed: existed, kept });
    shared.lock().building.remove(&key);
    shared.notify();
    removal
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
