use std::io;
use std::path::Path;

use super::hold_key::HoldKey;
use super::queue_place_of::queue_place_of;
use super::release_end::ReleaseEnd;
use super::release_hold::release_hold;
use super::remove_entries_and_record::remove_entries_and_record;
use super::service_shared::ServiceShared;
use super::take_writer_in::take_writer_in;
use super::{IndexRemoval, KeptIndexEntry, QueuePlace, REBUILD_IN_PROGRESS_MESSAGE};
use crate::folder::{index_folder, is_rebuild_in_progress_in, release_writer_lock_in};
use ::host_lock::writer::WRITER_LOCK_FILE;
use ::shared::git::canonical_path;
use ::store::location::{
    index_dir_in, remove_ting_entries_in, DiskEntryRemoval, KeptReason, RemovalFailure, RemovalReport,
};
use ::watch_sync::WatchSyncError;

pub(super) fn remove_index_root(shared: &ServiceShared, root: &str, folder: Option<&str>) -> Result<IndexRemoval, WatchSyncError> {
    let root = canonical_path(Path::new(root));
    let key = HoldKey::of(&root, folder);
    let name = &key.root;
    let folder = key.folder.as_deref();
    if matches!(queue_place_of(shared, name, folder), QueuePlace::Queued { .. }) {
        return Err(WatchSyncError::NotHeld(format!("{name} is queued; the index builder does not hold it yet")));
    }
    let data_folder = index_folder(folder);
    let index_dir = index_dir_in(&root, data_folder.as_deref());
    let existed = std::fs::symlink_metadata(&index_dir).is_ok();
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
    let taken = if existed { take_writer_in(&root, folder, "uninit") } else { Ok(()) };
    let removal = taken.and_then(|()| {
        let attempted = refuse_unless_closed(release_hold(shared, &key, !existed), name).and_then(|()| {
            match folder {
                None => remove_entries_and_record(&shared.options.state_dir, &root, data_folder.as_deref()),
                Some(_) => Ok(remove_ting_entries_in(&DiskEntryRemoval, &root, data_folder.as_deref())),
            }
            .map_err(|e| WatchSyncError::Failed(format!("could not remove the index of {name}: {e}")))
        });
        if existed {
            release_writer_lock_in(&root, folder, WRITER_LOCK_FILE);
        }
        let kept = finish_removal(attempted?, &index_dir, name)?;
        Ok(IndexRemoval { removed: existed, kept })
    });
    shared.lock().building.remove(&key);
    shared.notify();
    removal
}

fn refuse_unless_closed(end: ReleaseEnd, name: &str) -> Result<(), WatchSyncError> {
    match end {
        ReleaseEnd::Closed | ReleaseEnd::AfterOtherRelease => Ok(()),
        ReleaseEnd::StillOpen => Err(WatchSyncError::LockUnavailable(format!(
            "the index of {name} is still open in the index builder (PID {}) by another reader of it, such as a \
             sibling seed read or maintenance; uninit removed nothing; run uninit again once it closes",
            std::process::id()
        ))),
        ReleaseEnd::Stopping => Err(WatchSyncError::Failed("the index builder is stopping".into())),
    }
}

fn finish_removal(
    mut report: RemovalReport,
    index_dir: &Path,
    name: &str,
) -> Result<Vec<KeptIndexEntry>, WatchSyncError> {
    report.kept.retain(|entry| entry.reason != KeptReason::Lock || !is_gone(&entry.path));
    if report.failure.is_none() && report.kept.is_empty() {
        if let Err(error) = std::fs::remove_dir(index_dir) {
            if error.kind() != io::ErrorKind::NotFound {
                report.not_removed.push(index_dir.to_path_buf());
                report.failure = Some(RemovalFailure {
                    path: index_dir.to_path_buf(),
                    kind: error.kind(),
                    message: error.to_string(),
                });
            }
        }
    }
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

fn is_gone(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
}
