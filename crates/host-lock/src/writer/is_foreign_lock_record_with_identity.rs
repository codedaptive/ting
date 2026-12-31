//! Classifying a writer record against a caller-selected index identity.

use super::{read_index_identity_at_database, IndexIdentity, WriterLockInfo};
use ::store::location::{database_path_in, index_dir_in};
use crate::lockfile::is_process_alive;
use crate::lockfile::process_start_time;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::path::Path;

pub fn is_foreign_lock_record_with_identity(
    record: &WriterLockInfo,
    project_root: &Path,
    folder: Option<&str>,
    identity: impl FnOnce() -> Option<IndexIdentity>,
) -> bool {
    if record
        .pid_start
        .as_deref()
        .filter(|start| !start.is_empty())
        .is_some_and(|recorded| {
            is_process_alive(record.pid)
                && process_start_time(record.pid).is_some_and(|now| now != recorded)
        })
    {
        return true;
    }
    let here = std::fs::canonicalize(project_root).unwrap_or_else(|_| project_root.to_path_buf());
    let (Some(root), Some(dir_id), Some(db_id)) = (&record.root, &record.dir_id, &record.db_id) else {
        return false;
    };
    if [root, dir_id, db_id].iter().any(|part| part.is_empty()) || Path::new(root) == here {
        return false;
    }
    identity().is_some_and(|current| {
        // A holder follows replacements behind aliases, so its recorded identities may be obsolete.
        current.db_links == 1
            && *dir_id != current.dir_id
            && *db_id != current.db_id
            && !recorded_root_matches(Path::new(root), folder, &current)
    })
}

/// Whether the recorded root's index in `folder` is the selected one now: its database or its directory.
fn recorded_root_matches(root: &Path, folder: Option<&str>, current: &IndexIdentity) -> bool {
    read_index_identity_at_database(&database_path_in(root, folder))
        .is_some_and(|recorded| recorded.db_id == current.db_id)
        || dir_identity(&index_dir_in(root, folder)).is_some_and(|id| id == current.dir_id)
}

/// The `dev:ino` of `path`, None when it cannot be stat'd.
#[cfg(unix)]
fn dir_identity(path: &Path) -> Option<String> {
    std::fs::metadata(path)
        .ok()
        .map(|dir| format!("{}:{}", dir.dev(), dir.ino()))
}

/// None off unix, which has no `dev:ino`, as the fork's `statInode` on win32.
#[cfg(not(unix))]
fn dir_identity(_path: &Path) -> Option<String> {
    None
}
