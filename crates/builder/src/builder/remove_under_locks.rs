use std::io;
use std::path::Path;

use super::hold_key::HoldKey;
use super::release_hold::release_hold;
use super::removal_refusal::removal_refusal;
use super::remove_index_entries::remove_index_entries;
use super::service_shared::ServiceShared;
use super::take_writer_in::take_writer_in;
use super::non_ting_store_beside::non_ting_store_beside;
use super::ting_store_absent::ting_store_absent;
use super::REBUILD_IN_PROGRESS_MESSAGE;
use crate::folder::{read_writer_lock_in, release_writer_lock_in, try_acquire_writer_lock_in};
use crate::seed::unreadable_store_in;
use ::host_lock::writer::{WriterAcquire, REBUILD_LOCK_FILE, WRITER_LOCK_FILE};
use ::store::location::{KeptReason, RemovalFailure, RemovalReport, GITIGNORE_CONTENT, GITIGNORE_FILENAME};
use ::watch_sync::WatchSyncError;

const UNINIT_LOCK_MODE: &str = "uninit";

pub(super) fn remove_under_locks(
    shared: &ServiceShared,
    root: &Path,
    key: &HoldKey,
    index_dir: &Path,
) -> Result<(bool, RemovalReport), WatchSyncError> {
    if let Some(path) = unreadable_store_in(index_dir) {
        return Err(WatchSyncError::Failed(format!(
            "could not read {} to tell whether it is Ting's index; uninit removed nothing",
            path.display()
        )));
    }
    if let Some(report) = ting_store_absent(index_dir) {
        return Ok((false, report));
    }
    if let Some(path) = non_ting_store_beside(index_dir) {
        return Err(WatchSyncError::Failed(format!(
            "{} is not Ting's index file and sits beside Ting's index; uninit removed nothing",
            path.display()
        )));
    }
    let gitignore = index_dir.join(GITIGNORE_FILENAME);
    let had_gitignore = std::fs::symlink_metadata(&gitignore).is_ok();
    let mut removal = remove_locked(shared, root, key);
    match &mut removal {
        Ok(report) if report.failure.is_none() => remove_emptied_folder(index_dir, report),
        Err(_) if !had_gitignore => remove_own_gitignore(&gitignore),
        _ => {}
    }
    removal.map(|report| (true, report))
}

fn remove_locked(shared: &ServiceShared, root: &Path, key: &HoldKey) -> Result<RemovalReport, WatchSyncError> {
    let folder = key.folder.as_deref();
    let writer_was_ours =
        read_writer_lock_in(root, folder, WRITER_LOCK_FILE).is_some_and(|w| w.pid == std::process::id());
    if !matches!(
        try_acquire_writer_lock_in(root, folder, UNINIT_LOCK_MODE, REBUILD_LOCK_FILE),
        Ok(WriterAcquire::Acquired { .. })
    ) {
        return Err(WatchSyncError::LockUnavailable(REBUILD_IN_PROGRESS_MESSAGE.into()));
    }
    let removal = take_writer_in(root, folder, UNINIT_LOCK_MODE).and_then(|()| {
        let refusal = removal_refusal(shared, root, key, release_hold(shared, key, false));
        let keep_writer = refusal.is_some() && writer_was_ours;
        let removal = refusal.map_or_else(|| remove_index_entries(shared, root, key), Err);
        if !keep_writer {
            release_writer_lock_in(root, folder, WRITER_LOCK_FILE);
        }
        removal
    });
    release_writer_lock_in(root, folder, REBUILD_LOCK_FILE);
    removal
}

fn remove_own_gitignore(path: &Path) {
    if std::fs::read(path).is_ok_and(|content| content == GITIGNORE_CONTENT.as_bytes()) {
        let _ = std::fs::remove_file(path);
    }
}

fn remove_emptied_folder(index_dir: &Path, report: &mut RemovalReport) {
    report.kept.retain(|entry| {
        entry.reason != KeptReason::Lock
            || !std::fs::symlink_metadata(&entry.path).is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
    });
    if !report.kept.is_empty() {
        return;
    }
    match std::fs::remove_dir(index_dir) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => {
            report.not_removed.push(index_dir.to_path_buf());
            report.failure =
                Some(RemovalFailure { path: index_dir.to_path_buf(), kind: error.kind(), message: error.to_string() });
        }
        _ => {}
    }
}
