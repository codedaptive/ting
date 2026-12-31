//! Whether an index rebuild owns a project's index in a request's data folder.

use super::{is_rebuild_in_progress_at_path, read_index_identity_at_database};
use ::store::location::REBUILD_LOCK_FILE;
use ::store::location::{database_path_in, index_dir_in};
use std::path::Path;

/// Whether another live process holds `rebuild.pid` in the data folder `folder` names at `project_root`
/// (a raw `CCTING_DIR` as a request carries it; None is the store's default folder), judged against that
/// folder's database identity. The process's own `CCTING_DIR` plays no part.
pub fn is_rebuild_in_progress_in(project_root: &Path, folder: Option<&str>) -> bool {
    // Resolvable spellings of a root share one lock, as `writer_pid_path` resolves it.
    let root = std::fs::canonicalize(project_root).unwrap_or_else(|_| project_root.to_path_buf());
    is_rebuild_in_progress_at_path(
        project_root,
        &index_dir_in(&root, folder).join(REBUILD_LOCK_FILE),
        folder,
        || read_index_identity_at_database(&database_path_in(project_root, folder)),
    )
}
