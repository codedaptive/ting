use super::set_writer_state_dir::writer_state_dir;
use super::{IndexIdentity, WriterLockInfo};
use crate::lockfile::process_start_time;
use std::path::Path;

impl WriterLockInfo {
    pub(crate) fn stamped_with_identity(
        project_root: &Path,
        mode: &str,
        started_at: u64,
        identity: Option<IndexIdentity>,
    ) -> WriterLockInfo {
        WriterLockInfo {
            pid: std::process::id(),
            mode: mode.to_string(),
            started_at,
            state_dir: writer_state_dir(),
            ready: Some(false),
            root: Some(
                std::fs::canonicalize(project_root)
                    .unwrap_or_else(|_| project_root.to_path_buf())
                    .to_string_lossy()
                    .into_owned(),
            ),
            dir_id: identity.as_ref().map(|i| i.dir_id.clone()),
            db_id: identity.map(|i| i.db_id),
            pid_start: process_start_time(std::process::id()),
        }
    }
}
