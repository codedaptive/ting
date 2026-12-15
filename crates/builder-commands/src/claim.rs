use builder_folder::{is_rebuild_in_progress_in, try_acquire_writer_lock_in};
use builder_holds::{HoldKey, ServiceShared};
use host_lock::writer::{writer_lock_held_message, WriterAcquire, WRITER_LOCK_FILE};
use std::path::Path;
use watch_sync_errors::WatchSyncError;

/// Under one lock: `key` already in `building` is `UnderWay`; a rebuild in progress at `root` in `key`'s folder is
/// `RebuildHeld`;
/// otherwise `key` goes into `building`, the change is announced, and the answer is `Claimed`. Holding the lock from
/// the check to the insert means no `ensure` can queue a cold build of the root while `init` looks at its folder.
pub(crate) fn claim_init_root(shared: &ServiceShared, root: &Path, key: &HoldKey) -> InitClaim {
    let mut state = shared.lock();
    if state.building.contains(key) {
        return InitClaim::UnderWay;
    }
    if is_rebuild_in_progress_in(root, key.folder.as_deref()) {
        return InitClaim::RebuildHeld;
    }
    state.building.insert(key.clone());
    drop(state);
    shared.notify();
    InitClaim::Claimed
}

/// What `claim_init_root` found.
pub(crate) enum InitClaim {
    /// The key is now in `building`, this `init`'s: every exit before its build is queued takes it out again.
    Claimed,
    /// Work on the root is under way here (its key already in `building`): a seed or cold build, an index being
    /// closed (and reheld if the close fails) or removed, an abandoned index being discarded, or another `init`'s
    /// claim. Nothing was changed.
    UnderWay,
    /// Another process's rebuild holds the root (`rebuild.pid`); nothing was changed.
    RebuildHeld,
}

/// Takes `writer.pid` of `root` in `folder` (None: the default folder) in mode `mode`; a record of this process's
/// already there counts as taken. Another live process's record is `LockUnavailable` with host_lock's
/// `writer_lock_held_message`, as the CLI's own writer refusal reads; an error taking it is
/// `Failed` ("could not take writer.pid: <error>").
pub(crate) fn take_writer_in(root: &Path, folder: Option<&str>, mode: &str) -> Result<(), WatchSyncError> {
    match try_acquire_writer_lock_in(root, folder, mode, WRITER_LOCK_FILE) {
        Ok(WriterAcquire::Acquired { .. }) => Ok(()),
        Ok(WriterAcquire::Taken { existing, pid_path }) => {
            Err(WatchSyncError::LockUnavailable(writer_lock_held_message(existing.as_ref(), &pid_path)))
        }
        Err(e) => Err(WatchSyncError::Failed(format!("could not take writer.pid: {e}"))),
    }
}
