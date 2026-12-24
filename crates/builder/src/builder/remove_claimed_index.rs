use std::io;
use std::path::Path;

use super::hold_key::HoldKey;
use super::open_index_refusal::open_index_refusal;
use super::release_hold::release_hold;
use super::release_outcome::ReleaseOutcome;
use super::service_shared::ServiceShared;
use super::take_writer_in::take_writer_in;
use crate::folder::{
    lock_path_in, read_writer_lock_in, release_writer_lock_in, remove_ting_entries_in, try_acquire_writer_lock_in,
    TingRemoval,
};
use crate::registry::{registered_project_of, settle_project_if_unchanged, RecordSettlement};
use ::host_lock::writer::{writer_lock_held_message, WriterAcquire, REBUILD_LOCK_FILE, WRITER_LOCK_FILE};
use ::store::location::index_dir_in;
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
    let took_writer = existed
        && read_writer_lock_in(root, folder, WRITER_LOCK_FILE).is_none_or(|writer| writer.pid != std::process::id());
    if existed {
        take_writer_in(root, folder, UNINIT_MODE)?;
    }
    let free_taken_writer = || {
        if took_writer {
            release_writer_lock_in(root, folder, WRITER_LOCK_FILE);
        }
    };
    let (refusal, was_held) = {
        let state = shared.lock();
        let was_held = state.holds.get(key).is_some_and(|hold| !hold.closed);
        (open_index_refusal(&state, key, root, &ReleaseOutcome::Closed), was_held)
    };
    if let Some(refusal) = refusal {
        free_taken_writer();
        return Err(refusal);
    }
    let outcome = release_hold(shared, key, !existed);
    let refusal = open_index_refusal(&shared.lock(), key, root, &outcome);
    let took_rebuild = refusal.map_or_else(|| take_rebuild_left(root, folder), Err).inspect_err(|_| {
        if !(was_held && owe_open(shared, key)) {
            free_taken_writer();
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
            remove_emptied_folder(&index_dir_in(root, data_folder))?;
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

fn owe_open(shared: &ServiceShared, key: &HoldKey) -> bool {
    let mut state = shared.lock();
    if state.stopping {
        return false;
    }
    if !state.holds.contains_key(key) {
        state.layer_builds_owed.insert(key.clone());
    }
    true
}

fn remove_emptied_folder(dir: &Path) -> io::Result<()> {
    match std::fs::remove_dir(dir) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(io::Error::new(e.kind(), format!("{}: {e}", dir.display()))),
        _ => Ok(()),
    }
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
