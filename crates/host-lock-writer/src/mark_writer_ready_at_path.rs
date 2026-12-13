//! Marking the writer caught up, at an exact lock path.

use super::{read_writer_lock_at_path, IndexIdentity};
use crate::lockfile::write_exclusive_temp;
use std::path::Path;

/// Rewrites this process's record at `lock_path` with `ready: true`, keeping its stamp, as the fork's
/// `markWriterReady`: through a private temp file renamed over the lock, so no reader sees it partly written.
/// Nothing is written when the record (read by `read_writer_lock_at_path` against `identity`) is absent, not
/// this process's, or already marked ready.
/// The copied-index check probes the recorded root's `folder` index folder and database (the default
/// folder when None).
pub fn mark_writer_ready_at_path(
    project_root: &Path,
    lock_path: &Path,
    folder: Option<&str>,
    identity: impl FnOnce() -> Option<IndexIdentity>,
) -> std::io::Result<()> {
    let Some(mut info) = read_writer_lock_at_path(project_root, lock_path, folder, identity) else {
        return Ok(());
    };
    if info.pid != std::process::id() {
        return Ok(());
    }
    if info.ready == Some(true) {
        return Ok(());
    }
    info.ready = Some(true);
    let body = serde_json::to_string(&info).unwrap_or_default() + "\n";
    let tmp = write_exclusive_temp(lock_path, &body)?;
    let renamed = std::fs::rename(&tmp, lock_path);
    let _ = std::fs::remove_file(&tmp);
    renamed
}
