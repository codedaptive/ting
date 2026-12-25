//! Marking the writer caught up.

use super::{mark_writer_ready_at_path, process_index_folder, read_index_identity, writer_pid_path};
use ::store::location::WRITER_LOCK_FILE;
use std::path::Path;

/// Marks this process's `writer.pid` in `project_root`'s index folder named by the process's own
/// `CCTING_DIR` ready: `mark_writer_ready_at_path` on that file and folder, judged against the project's
/// index identity there.
pub fn mark_writer_ready(project_root: &Path) -> std::io::Result<()> {
    let folder = process_index_folder();
    mark_writer_ready_at_path(
        project_root,
        &writer_pid_path(project_root, WRITER_LOCK_FILE),
        folder.as_deref(),
        || read_index_identity(project_root),
    )
}
