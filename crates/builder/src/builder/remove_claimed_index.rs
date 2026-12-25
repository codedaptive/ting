use std::io;
use std::path::Path;

use super::hold_key::HoldKey;
use super::open_index_refusal::open_index_refusal;
use super::opens_hold::opens_hold;
use super::release_hold::release_hold;
use super::service_shared::ServiceShared;
use super::take_writer_in::take_writer_in;
use crate::folder::{
    lock_path_in, read_writer_lock_in, release_writer_lock_in, remove_ting_entries_in, try_acquire_writer_lock_in,
    TingRemoval,
};
use crate::registry::{registered_project_of, settle_project_if_unchanged, RecordSettlement};
use ::host_lock::lockfile::is_process_alive;
use ::host_lock::writer::{writer_lock_held_message, WriterAcquire, REBUILD_LOCK_FILE, WRITER_LOCK_FILE};
use ::store::location::{database_path_in, is_foreign_store_file, remove_empty_index_dir_in, DiskEntryRemoval};
use ::watch_sync::WatchSyncError;

pub(super) const UNINIT_MODE: &str = "uninit";

struct RemovalLocks<'a> {
    root: &'a Path,
    folder: Option<&'a str>,
    writer: bool,
    rebuild: bool,
}

impl Drop for RemovalLocks<'_> {
    fn drop(&mut self) {
        if self.writer {
            release_writer_lock_in(self.root, self.folder, WRITER_LOCK_FILE);
        }
        if self.rebuild {
            release_writer_lock_in(self.root, self.folder, REBUILD_LOCK_FILE);
        }
    }
}

pub(super) fn remove_claimed_index(
    shared: &ServiceShared,
    key: &HoldKey,
    root: &Path,
    data_folder: Option<&str>,
    found: Option<std::fs::FileType>,
) -> Result<TingRemoval, WatchSyncError> {
    let folder = key.folder.as_deref();
    let real_folder = found.is_some_and(|kind| kind.is_dir());
    if !real_folder {
        return remove_released_index(shared, key, root, data_folder, found);
    }
    refuse_other_writer(root, folder)?;
    let already_ours =
        read_writer_lock_in(root, folder, WRITER_LOCK_FILE).is_some_and(|holder| holder.pid == std::process::id());
    take_writer_in(root, folder, UNINIT_MODE)?;
    remove_released_index(shared, key, root, data_folder, found).inspect_err(|_| {
        if !already_ours {
            release_unadopted_writer(shared, key, root);
        }
    })
}

fn release_unadopted_writer(shared: &ServiceShared, key: &HoldKey, root: &Path) {
    let state = shared.lock();
    let adopted = state.holds.get(key).is_some_and(|hold| hold.owner)
        || state.queue.state().running.iter().any(|job| opens_hold(job, key));
    if !adopted {
        release_writer_lock_in(root, key.folder.as_deref(), WRITER_LOCK_FILE);
    }
}

fn remove_released_index(
    shared: &ServiceShared,
    key: &HoldKey,
    root: &Path,
    data_folder: Option<&str>,
    found: Option<std::fs::FileType>,
) -> Result<TingRemoval, WatchSyncError> {
    let folder = key.folder.as_deref();
    let real_folder = found.is_some_and(|kind| kind.is_dir());
    let was_held = {
        let state = shared.lock();
        if let Some(refusal) = open_index_refusal(&state, key, root, None) {
            return Err(refusal);
        }
        state.holds.get(key).is_some_and(|hold| !hold.closed)
    };
    let outcome = release_hold(shared, key, found.is_none());
    let refusal = open_index_refusal(&shared.lock(), key, root, Some(&outcome));
    let lock_rebuild = || {
        let ours = real_folder && !is_foreign_store_file(&database_path_in(root, data_folder));
        take_rebuild_left(root, folder, ours)
    };
    let rebuild = refusal.map_or_else(lock_rebuild, Err).inspect_err(|_| {
        let mut state = shared.lock();
        if was_held && !state.stopping && !state.holds.contains_key(key) {
            state.layer_builds_owed.insert(key.clone());
        }
    })?;
    let unheld = !shared.lock().holds.contains_key(key);
    if found.is_some_and(|kind| kind.is_symlink()) && unheld {
        release_writer_lock_in(root, folder, WRITER_LOCK_FILE);
    }
    let locks = RemovalLocks { root, folder, writer: unheld, rebuild };
    let mut held = Some(locks);
    let mut remove_folder = || -> io::Result<TingRemoval> {
        let removal = remove_ting_entries_in(root, data_folder);
        drop(held.take());
        let removal = removal?;
        if real_folder && removal.kept.is_empty() {
            remove_empty_index_dir_in(&DiskEntryRemoval, root, data_folder)
                .map_err(|e| io::Error::new(e.kind, format!("{}: {}", e.path.display(), e.message)))?;
        }
        Ok(removal)
    };
    let removed = match folder {
        None => remove_with_record(&shared.options.state_dir, root, remove_folder),
        Some(_) => remove_folder(),
    };
    removed.map_err(|e| WatchSyncError::Failed(format!("could not remove the index of {}: {e}", key.root)))
}

fn refuse_other_writer(root: &Path, folder: Option<&str>) -> Result<(), WatchSyncError> {
    let holder = read_writer_lock_in(root, folder, WRITER_LOCK_FILE)
        .filter(|holder| holder.pid > 0 && holder.pid != std::process::id() && is_process_alive(holder.pid));
    match holder {
        Some(holder) => Err(WatchSyncError::LockUnavailable(writer_lock_held_message(
            Some(&holder),
            &lock_path_in(root, folder, WRITER_LOCK_FILE),
        ))),
        None => Ok(()),
    }
}

fn take_rebuild_left(root: &Path, folder: Option<&str>, lock_folder: bool) -> Result<bool, WatchSyncError> {
    if !lock_folder || std::fs::symlink_metadata(lock_path_in(root, folder, REBUILD_LOCK_FILE)).is_err() {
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
    mut remove_folder: impl FnMut() -> io::Result<TingRemoval>,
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
