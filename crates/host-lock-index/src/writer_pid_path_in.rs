//! Where a project's writer lock lives for a request's folder.

use super::writer_pid_path;
use ::store::location::index_dir_in;
use std::path::{Path, PathBuf};

/// `lock_file` of `project_root` in the index folder `folder` names: for a named folder (trimmed, not blank), in that
/// folder of the canonical root (an unresolved root kept as written, as `writer_pid_path` does); for None or a blank
/// name, `writer_pid_path`, in the process's own folder. The builder places its lock files the same way, so the path
/// names the file the builder took.
pub fn writer_pid_path_in(project_root: &Path, folder: Option<&str>, lock_file: &str) -> PathBuf {
    let Some(name) = folder.map(str::trim).filter(|name| !name.is_empty()) else {
        return writer_pid_path(project_root, lock_file);
    };
    let root = std::fs::canonicalize(project_root).unwrap_or_else(|_| project_root.to_path_buf());
    index_dir_in(&root, Some(name)).join(lock_file)
}
