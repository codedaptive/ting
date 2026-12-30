//! `take_writer_in`: take a root's `writer.pid` in an index folder for an explicit `init`, `index` or `removeIndex`.
//! It reads and writes real lock files, so it has no sibling test: proved, through `await_explicit_build` and
//! `remove_index_root`, by zit_init_holds_named_writer_during_build, zit_index_holds_named_writer_during_build and
//! zit_remove_refuses_foreign_writer in crates/ccting/tests/sync/builder_index_requests.rs.

use std::path::Path;

use crate::folder::try_acquire_writer_lock_in;
use ::host_lock::writer::{writer_lock_held_message, WriterAcquire, WRITER_LOCK_FILE};
use ::watch_sync::WatchSyncError;

/// Takes `writer.pid` of `root` in `folder` (None: the default folder) in mode `mode`; a record of this process's
/// already there counts as taken. Another live process's record is `LockUnavailable` with host_lock's
/// `writer_lock_held_message`, as the CLI's own writer refusal reads; an error taking it is
/// `Failed` ("could not take writer.pid: <error>").
pub(super) fn take_writer_in(root: &Path, folder: Option<&str>, mode: &str) -> Result<(), WatchSyncError> {
    match try_acquire_writer_lock_in(root, folder, mode, WRITER_LOCK_FILE) {
        Ok(WriterAcquire::Acquired { .. }) => Ok(()),
        Ok(WriterAcquire::Taken { existing, pid_path }) => {
            Err(WatchSyncError::LockUnavailable(writer_lock_held_message(existing.as_ref(), &pid_path)))
        }
        Err(e) => Err(WatchSyncError::Failed(format!("could not take writer.pid: {e}"))),
    }
}
