//! Taking a project's writer lock.

use super::{
    process_index_folder, read_index_identity, try_acquire_writer_lock_at_path_in, writer_pid_path,
    WriterAcquire,
};
use std::path::Path;

/// Takes the owner's selected `lock_file` of `project_root` in the process's own folder (`CCTING_DIR`),
/// judged against the project's index identity in that folder.
/// Shared acquisition preserves same-PID ownership, live-holder refusal, and snapshot-checked takeover.
/// Returns an error when the index folder cannot be created or the lock cannot be written.
pub fn try_acquire_writer_lock(
    project_root: &Path,
    mode: &str,
    lock_file: &str,
) -> std::io::Result<WriterAcquire> {
    let folder = process_index_folder();
    try_acquire_writer_lock_at_path_in(
        project_root,
        &writer_pid_path(project_root, lock_file),
        mode,
        folder.as_deref(),
        || read_index_identity(project_root),
    )
}
