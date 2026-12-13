//! Taking a writer slot at an exact lock-file path, judged against the default index folder.

use super::{try_acquire_writer_lock_at_path_in, IndexIdentity, WriterAcquire};
use std::path::Path;

/// `try_acquire_writer_lock_at_path_in` with no folder name: a copied holder is judged against the
/// recorded root's default folder. A lock in a named index folder uses the `_in` form; root-based callers,
/// whose lock is in the process's own folder (`CCTING_DIR`), use `try_acquire_writer_lock`.
pub fn try_acquire_writer_lock_at_path(
    project_root: &Path,
    pid_path: &Path,
    mode: &str,
    identity: impl Fn() -> Option<IndexIdentity>,
) -> std::io::Result<WriterAcquire> {
    try_acquire_writer_lock_at_path_in(project_root, pid_path, mode, None, identity)
}
