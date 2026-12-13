//! Letting go of a writer lock.

use super::{release_writer_lock_at_path, writer_pid_path};
use std::path::Path;

/// Removes `lock_file` of `project_root` if its record is this process's, as the fork's `releaseWriterLock`.
/// Best effort: a lock left behind names a dead pid once this process exits, which makes it stale.
pub fn release_writer_lock(project_root: &Path, lock_file: &str) {
    release_writer_lock_at_path(&writer_pid_path(project_root, lock_file));
}
