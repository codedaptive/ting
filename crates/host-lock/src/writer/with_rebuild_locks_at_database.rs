//! Rebuild coordination in one caller-selected database folder.

use super::{
    release_writer_lock_at_path, try_acquire_writer_lock_at_path_in, writer_lock_held_message, IndexIdentity, WriterAcquire,
};
use ::store::location::{REBUILD_LOCK_FILE, WRITER_LOCK_FILE};
use crate::control::ReleaseOutcome;
use ::shared::PROGRAM_NAME;
use std::path::{Path, PathBuf};

/// Holds the selected database's fence before requesting server release, then its writer through work.
/// The folder is made real before acquisition so root-symlink retargeting cannot redirect either guard.
/// Cleanup retains the acquired paths through success, errors and unwinding, with PID-owned best effort.
/// The release callback receives the canonical root; failed confirmation never reaches the work.
/// Both guards judge a copied holder against the recorded root's `folder` (the default folder when None).
pub fn with_rebuild_locks_at_database<T>(
    root: &Path,
    db_path: &Path,
    folder: Option<&str>,
    identity: impl Fn() -> Option<IndexIdentity>,
    release: impl FnOnce(&Path) -> ReleaseOutcome,
    rebuild: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    let dir = db_path
        .parent()
        .ok_or("The index database path has no parent directory.")?;
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let dir = std::fs::canonicalize(dir).map_err(|e| e.to_string())?;
    let _fence = match try_acquire_writer_lock_at_path_in(
        root,
        &dir.join(REBUILD_LOCK_FILE),
        "rebuild",
        folder,
        &identity,
    )
    .map_err(|e| e.to_string())?
    {
        WriterAcquire::Acquired { pid_path, .. } => OwnedLock(pid_path),
        WriterAcquire::Taken { .. } => {
            return Err("Another index rebuild is already in progress.".into());
        }
    };
    let real = std::fs::canonicalize(root).map_err(|e| e.to_string())?;
    if release(&real) == ReleaseOutcome::Failed {
        return Err(format!("The Ting server did not confirm that it released {}, so it may still hold the database open. Stop it with `{PROGRAM_NAME} daemon --stop` (clients reconnect and start a fresh one), then retry `{PROGRAM_NAME} index`.", real.display()));
    }
    let _writer = match try_acquire_writer_lock_at_path_in(
        &real,
        &dir.join(WRITER_LOCK_FILE),
        "rebuild",
        folder,
        &identity,
    )
    .map_err(|e| e.to_string())?
    {
        WriterAcquire::Acquired { pid_path, .. } => OwnedLock(pid_path),
        WriterAcquire::Taken { existing, pid_path } => {
            return Err(writer_lock_held_message(existing.as_ref(), &pid_path));
        }
    };
    rebuild()
}

struct OwnedLock(PathBuf);

impl Drop for OwnedLock {
    fn drop(&mut self) {
        release_writer_lock_at_path(&self.0);
    }
}
