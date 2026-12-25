//! Whether an index rebuild owns a project.

use super::{
    is_rebuild_in_progress_at_path, process_index_folder, read_index_identity, writer_pid_path,
};
use ::store::location::REBUILD_LOCK_FILE;
use std::path::Path;

/// Whether another live process holds `rebuild.pid` in `project_root`'s index folder named by the process's
/// own `CCTING_DIR`: `is_rebuild_in_progress_at_path` on that file and folder, judged against the project's
/// index identity there.
pub fn is_rebuild_in_progress(project_root: &Path) -> bool {
    let folder = process_index_folder();
    is_rebuild_in_progress_at_path(
        project_root,
        &writer_pid_path(project_root, REBUILD_LOCK_FILE),
        folder.as_deref(),
        || read_index_identity(project_root),
    )
}
