//! Taking a writer slot at an exact lock-file path, judged against an index folder (the default
//! folder when none is named).

use super::{
    decode_writer_lock, is_foreign_lock_record_with_identity, IndexIdentity, WriterAcquire,
    WriterLockInfo,
};
use crate::lockfile::create_lock_file;
use crate::lockfile::is_process_alive;
use crate::lockfile::remove_lock_if_unchanged;
use crate::lockfile::snapshot_lock;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// Creates a complete stamped record at `pid_path`, or judges its holder from one snapshot.
/// Foreign, malformed and dead holders can be replaced only while that snapshot remains unchanged.
/// This process's record is already acquired; another live holder or an unreadable lock stays taken.
/// `identity` supplies the index used for both stamping and copied-record classification; the
/// copied-index check probes the recorded root's `folder` index folder (the default folder when None).
pub fn try_acquire_writer_lock_at_path_in(
    project_root: &Path,
    pid_path: &Path,
    mode: &str,
    folder: Option<&str>,
    identity: impl Fn() -> Option<IndexIdentity>,
) -> std::io::Result<WriterAcquire> {
    if let Some(dir) = pid_path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let info = WriterLockInfo::stamped_with_identity(
        project_root,
        mode,
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or_default()),
        identity(),
    );
    let body = serde_json::to_string(&info).unwrap_or_default() + "\n";
    let attempt = || -> std::io::Result<(WriterAcquire, Option<_>)> {
        if create_lock_file(pid_path, &body)? {
            return Ok((
                WriterAcquire::Acquired {
                    pid_path: pid_path.to_path_buf(),
                    info: info.clone(),
                },
                None,
            ));
        }
        let snapshot = snapshot_lock(pid_path).ok().flatten();
        let existing = snapshot
            .as_ref()
            .and_then(|s| decode_writer_lock(&s.raw, None))
            .filter(|record| {
                !is_foreign_lock_record_with_identity(record, project_root, folder, &identity)
            });
        Ok((
            WriterAcquire::Taken {
                existing,
                pid_path: pid_path.to_path_buf(),
            },
            snapshot,
        ))
    };
    let (first, snapshot) = attempt()?;
    let WriterAcquire::Taken { existing, .. } = &first else {
        return Ok(first);
    };
    match existing {
        Some(holder) if holder.pid == std::process::id() => Ok(WriterAcquire::Acquired {
            pid_path: pid_path.to_path_buf(),
            info: holder.clone(),
        }),
        Some(holder) if holder.pid > 0 && is_process_alive(holder.pid) => Ok(first),
        _ => {
            let Some(snapshot) = snapshot else {
                return Ok(first);
            };
            remove_lock_if_unchanged(pid_path, &snapshot);
            Ok(attempt()?.0)
        }
    }
}
