//! `remove_database_files`: delete an index file and its WAL sidecars (the fork's `removeDatabaseFiles`).

use std::io;
use std::path::Path;

use super::sidecar_path::sidecar_path;

/// SQLite's sidecar files in WAL mode, which PersistenceKit always sets: the write-ahead log and its shared-memory
/// index.
const WAL_SIDECAR_SUFFIXES: [&str; 2] = ["-wal", "-shm"];

/// Delete the database at `db_path` and its `-wal` and `-shm` sidecars. This is how a full re-index discards an
/// existing database: unlinking costs the same whatever the database's size, where deleting every row of a large
/// index costs time in proportion to it, and it reclaims the disk a bloated WAL holds.
///
/// The main file goes first; its removal is the one that must succeed, and its error is returned. A file that is
/// already missing counts as removed. POSIX removes the directory entry even while another process holds the file
/// open. The sidecars are best-effort: SQLite recreates them on the next open, so a leftover one is harmless.
pub fn remove_database_files(db_path: &Path) -> io::Result<()> {
    match std::fs::remove_file(db_path) {
        Ok(()) => {}
        Err(err) if err.kind() == io::ErrorKind::NotFound => {}
        Err(err) => return Err(err),
    }
    for suffix in WAL_SIDECAR_SUFFIXES {
        // A sidecar still held or locked is harmless: SQLite rebuilds it on open.
        let _ = std::fs::remove_file(sidecar_path(db_path, suffix));
    }
    Ok(())
}
