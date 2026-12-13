//! `base_path`: one base tier file of the sidecar.

use super::base_prefix::BASE_PREFIX;
use std::path::{Path, PathBuf};

/// The base tier beside `sidecar` that the rebuild of `generation` wrote. Each rebuild writes a new file and never
/// edits it, so a reader still holding an older base reads a whole, unchanging file while the writer moves on; a file
/// is never renamed over one a reader may have open (SQLite's WAL index would then be shared by two files).
pub fn base_path(sidecar: &Path, generation: i64) -> PathBuf {
    sidecar.with_file_name(format!("{BASE_PREFIX}{generation}.db"))
}

/// The delta tier beside `sidecar`: the Kit's posting tables for the nodes synced since the last rebuild. It is a
/// file of its own with a connection of its own, so `commit` can nest the delta's transaction inside the sidecar's
/// without the one waiting on the other's lock. The writer's first `commit` creates it.
pub fn delta_path(sidecar: &Path) -> PathBuf {
    sidecar.with_file_name("ccting-search-delta.db")
}

/// Delete every base tier file beside `sidecar` (each generation's `.db`, its `-wal` and `-shm`, and an unfinished
/// build) except those of generation `keep`; `None` deletes them all. Best-effort: a file that cannot be deleted is
/// left for the next rebuild or discard, and a missing folder deletes nothing.
///
/// A reader may still hold an older base open. POSIX keeps an unlinked file readable through the descriptors open on
/// it, and a base file is never written after its rebuild, so the reader finishes on the whole old file and opens
/// the current one at its next generation check.
pub fn remove_base_files(sidecar: &Path, keep: Option<i64>) {
    let Some(dir) = sidecar.parent() else {
        return;
    };
    let dir = if dir.as_os_str().is_empty() {
        Path::new(".")
    } else {
        dir
    };
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let keep = keep.map(|generation| generation.to_string());
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(rest) = name.to_str().and_then(|n| n.strip_prefix(BASE_PREFIX)) else {
            continue;
        };
        let generation = rest.split('.').next().unwrap_or("");
        if keep.as_deref() != Some(generation) {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}
