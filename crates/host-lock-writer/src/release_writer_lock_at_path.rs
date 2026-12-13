//! Releasing this process's lock at an exact path.

use super::decode_writer_lock;
use std::path::Path;

/// Best-effort removal of `pid_path` only when its decoded record names this process.
/// This is a PID ownership check, not a snapshot-checked unlink of a potentially replaced record.
pub fn release_writer_lock_at_path(pid_path: &Path) {
    if std::fs::read_to_string(pid_path)
        .ok()
        .and_then(|raw| decode_writer_lock(&raw, None))
        .is_some_and(|info| info.pid == std::process::id())
    {
        let _ = std::fs::remove_file(pid_path);
    }
}
