use std::io;
use std::path::Path;

use super::hold_key::HoldKey;
use super::release_end::ReleaseEnd;
use super::release_hold::release_hold;
use super::remove_entries_and_record::remove_entries_and_record;
use super::service_shared::ServiceShared;
use super::take_writer_in::take_writer_in;
use super::REBUILD_IN_PROGRESS_MESSAGE;
use crate::folder::{
    index_folder, lock_path_in, read_writer_lock_in, release_writer_lock_in, try_acquire_writer_lock_in,
};
use ::host_lock::writer::{
    writer_lock_held_message, WriterAcquire, WriterLockInfo, REBUILD_LOCK_FILE, WRITER_LOCK_FILE,
};
use ::store::location::{
    index_dir_in, remove_ting_entries_in, DiskEntryRemoval, KeptReason, RemovalFailure, RemovalReport,
};
use ::watch_sync::WatchSyncError;

const UNINIT_LOCK_MODE: &str = "uninit";

pub(super) fn remove_under_locks(
    shared: &ServiceShared,
    root: &Path,
    key: &HoldKey,
    existed: bool,
) -> Result<RemovalReport, WatchSyncError> {
    let name = &key.root;
    let folder = key.folder.as_deref();
    let data_folder = index_folder(folder);
    let remove_entries = || remove_ting_entries_in(&DiskEntryRemoval, root, data_folder.as_deref());
    let remove_after = |end| {
        refuse_unless_closed(shared, root, key, end)?;
        if folder.is_some() {
            return Ok(remove_entries());
        }
        remove_entries_and_record(&shared.options.state_dir, root, data_folder.as_deref())
            .map_err(|e| WatchSyncError::Failed(format!("could not remove the index of {name}: {e}")))
    };
    if !existed {
        return remove_after(release_hold(shared, key, true));
    }
    let writer_was_ours =
        read_writer_lock_in(root, folder, WRITER_LOCK_FILE).is_some_and(|w| w.pid == std::process::id());
    if !matches!(
        try_acquire_writer_lock_in(root, folder, UNINIT_LOCK_MODE, REBUILD_LOCK_FILE),
        Ok(WriterAcquire::Acquired { .. })
    ) {
        return Err(WatchSyncError::LockUnavailable(REBUILD_IN_PROGRESS_MESSAGE.into()));
    }
    let locked = take_writer_in(root, folder, UNINIT_LOCK_MODE).and_then(|()| {
        let end = release_hold(shared, key, false);
        let report = remove_after(end);
        if end != ReleaseEnd::Stopping || !writer_was_ours {
            release_writer_lock_in(root, folder, WRITER_LOCK_FILE);
        }
        report
    });
    release_writer_lock_in(root, folder, REBUILD_LOCK_FILE);
    let mut report = locked?;
    if report.failure.is_none() {
        remove_emptied_folder(&index_dir_in(root, data_folder.as_deref()), &mut report);
    }
    Ok(report)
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

fn refuse_unless_closed(
    shared: &ServiceShared,
    root: &Path,
    key: &HoldKey,
    end: ReleaseEnd,
) -> Result<(), WatchSyncError> {
    match end {
        ReleaseEnd::Closed | ReleaseEnd::AfterOtherRelease => Ok(()),
        ReleaseEnd::StillOpen => {
            let holders = shared.lock().store_users.get(key).map(|users| users.join(", "));
            let holder = holders.as_deref().unwrap_or("an untracked reader in the index builder");
            Err(WatchSyncError::LockUnavailable(writer_lock_held_message(
                Some(&WriterLockInfo::stamped(root, holder, 0)),
                &lock_path_in(root, key.folder.as_deref(), WRITER_LOCK_FILE),
            )))
        }
        ReleaseEnd::Stopping => Err(WatchSyncError::Failed("the index builder is stopping".into())),
    }
}
