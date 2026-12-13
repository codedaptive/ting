//! Whether an index rebuild holds a lock at an exact path.

use super::{read_writer_lock_at_path, IndexIdentity};
use crate::lockfile::is_process_alive;
use std::path::Path;

/// Whether another live process holds the rebuild lock at `lock_path`, as the fork's `isRebuildInProgress`:
/// the rebuild takes it before asking the server to let go of the project, so a tool call in the gap must not
/// reopen the index. A record foreign to `project_root` judged against `identity` (a copied index's, or a
/// killed rebuild's pid since reused) is no rebuild.
/// The copied-index check probes the recorded root's `folder` index folder and database (the default
/// folder when None).
pub fn is_rebuild_in_progress_at_path(
    project_root: &Path,
    lock_path: &Path,
    folder: Option<&str>,
    identity: impl FnOnce() -> Option<IndexIdentity>,
) -> bool {
    read_writer_lock_at_path(project_root, lock_path, folder, identity)
        .is_some_and(|lock| lock.pid != std::process::id() && is_process_alive(lock.pid))
}
