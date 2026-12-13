//! Reading a writer lock without taking it.

use super::{
    process_index_folder, read_index_identity, read_writer_lock_at_path, writer_pid_path,
    WriterLockInfo,
};
use std::path::Path;

/// The holder of `lock_file` in `project_root`'s index folder named by the process's own `CCTING_DIR`:
/// `read_writer_lock_at_path` on that file and folder, judged against the project's index identity there
/// (`read_index_identity`).
pub fn read_writer_lock(project_root: &Path, lock_file: &str) -> Option<WriterLockInfo> {
    let folder = process_index_folder();
    read_writer_lock_at_path(
        project_root,
        &writer_pid_path(project_root, lock_file),
        folder.as_deref(),
        || read_index_identity(project_root),
    )
}
