//! `WriterLockInfo::stamped`.

use super::{read_index_identity, WriterLockInfo};
use std::path::Path;

impl WriterLockInfo {
    /// The record this process writes for `mode` at `started_at` (ms), with the canonical root,
    /// the project's index identity in the process's own folder (`CCTING_DIR`) when readable, and this
    /// process's start time when readable.
    pub fn stamped(project_root: &Path, mode: &str, started_at: u64) -> WriterLockInfo {
        Self::stamped_with_identity(project_root, mode, started_at, read_index_identity(project_root))
    }
}
