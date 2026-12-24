use std::io;
use std::path::Path;

use super::hold_key::HoldKey;
use super::release_hold::release_hold;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::take_writer_in::take_writer_in;
use crate::folder::{
    lock_path_in, read_writer_lock_in, release_writer_lock_in, remove_ting_entries_in, try_acquire_writer_lock_in,
    TingRemoval,
};
use crate::registry::{registered_project_of, settle_project_if_unchanged, RecordSettlement};
use ::host_lock::writer::{
    writer_lock_held_message, WriterAcquire, WriterLockInfo, REBUILD_LOCK_FILE, WRITER_LOCK_FILE,
};
use ::watch_sync::WatchSyncError;

const UNINIT_MODE: &str = "uninit";

pub(super) fn remove_claimed_index(
    shared: &ServiceShared,
    key: &HoldKey,
    root: &Path,
    data_folder: Option<&str>,
    existed: bool,
) -> Result<TingRemoval, WatchSyncError> {
    let folder = key.folder.as_deref();
    let writer_was_ours =
        read_writer_lock_in(root, folder, WRITER_LOCK_FILE).is_some_and(|writer| writer.pid == std::process::id());
    if existed {
        take_writer_in(root, folder, UNINIT_MODE)?;
    }
    let closing_elsewhere = shared.lock().holds.get(key).is_some_and(|hold| hold.closed);
    let closed = release_hold(shared, key, !existed) || closing_elsewhere;
    let refusal = open_index_refusal(&shared.lock(), key, root, closed);
    let took_rebuild = refusal.map_or_else(|| take_rebuild_left(root, folder), Err).inspect_err(|_| {
        if existed && !writer_was_ours {
            release_writer_lock_in(root, folder, WRITER_LOCK_FILE);
        }
    })?;
    let free_writer = existed && !shared.lock().holds.contains_key(key);
    let let_go = || {
        if free_writer {
            release_writer_lock_in(root, folder, WRITER_LOCK_FILE);
        }
        if took_rebuild {
            release_writer_lock_in(root, folder, REBUILD_LOCK_FILE);
        }
    };
    let remove_folder = || -> io::Result<TingRemoval> {
        let removal = remove_ting_entries_in(root, data_folder);
        let_go();
        let removal = removal?;
        if removal.kept.is_empty() {
            remove_ting_entries_in(root, data_folder)?;
        }
        Ok(removal)
    };
    let removed = match folder {
        None => remove_with_record(&shared.options.state_dir, root, remove_folder),
        Some(_) => remove_folder(),
    };
    let_go();
    removed.map_err(|e| WatchSyncError::Failed(format!("could not remove the index of {}: {e}", key.root)))
}

fn open_index_refusal(state: &ServiceState, key: &HoldKey, root: &Path, closed: bool) -> Option<WatchSyncError> {
    if state.stopping {
        return Some(WatchSyncError::Failed("the index builder is stopping".into()));
    }
    let holders = match state.store_users.get(key) {
        Some(users) if !users.is_empty() => users.join(", "),
        _ if !closed => "an unrecorded handle".to_string(),
        _ => return None,
    };
    let info = WriterLockInfo::stamped(root, &holders, 0);
    let pid_path = lock_path_in(root, key.folder.as_deref(), WRITER_LOCK_FILE);
    Some(WatchSyncError::LockUnavailable(writer_lock_held_message(Some(&info), &pid_path)))
}

fn take_rebuild_left(root: &Path, folder: Option<&str>) -> Result<bool, WatchSyncError> {
    if std::fs::symlink_metadata(lock_path_in(root, folder, REBUILD_LOCK_FILE)).is_err() {
        return Ok(false);
    }
    match try_acquire_writer_lock_in(root, folder, UNINIT_MODE, REBUILD_LOCK_FILE) {
        Ok(WriterAcquire::Acquired { .. }) => Ok(true),
        Ok(WriterAcquire::Taken { existing, pid_path }) => {
            Err(WatchSyncError::LockUnavailable(writer_lock_held_message(existing.as_ref(), &pid_path)))
        }
        Err(e) => Err(WatchSyncError::Failed(format!("could not take rebuild.pid: {e}"))),
    }
}

fn remove_with_record(
    state_dir: &Path,
    root: &Path,
    remove_folder: impl Fn() -> io::Result<TingRemoval>,
) -> io::Result<TingRemoval> {
    let mut removed = None;
    if let Some(record) = registered_project_of(state_dir, root) {
        settle_project_if_unchanged(state_dir, &record, || {
            removed = Some(remove_folder()?);
            Ok(RecordSettlement::Remove)
        })?;
    }
    removed.map_or_else(remove_folder, Ok)
}
