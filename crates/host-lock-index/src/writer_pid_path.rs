//! Where a project's writer lock lives.

use ::store::location::index_dir;
use std::path::{Path, PathBuf};

/// The lock in the owner's selected data directory, as the fork's `getWriterPidPath`. Resolvable project
/// spellings share their canonical root; an unresolved root is kept as written.
pub fn writer_pid_path(project_root: &Path, lock_file: &str) -> PathBuf {
    let root = std::fs::canonicalize(project_root).unwrap_or_else(|_| project_root.to_path_buf());
    index_dir(&root).join(lock_file)
}
