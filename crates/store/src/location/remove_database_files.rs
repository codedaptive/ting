use std::io;
use std::path::Path;

use super::sidecar_path::sidecar_path;
use super::SQLITE_SIDE_SUFFIXES;

pub fn remove_database_files(db_path: &Path) -> io::Result<()> {
    match std::fs::remove_file(db_path) {
        Ok(()) => {}
        Err(err) if err.kind() == io::ErrorKind::NotFound => {}
        Err(err) => return Err(err),
    }
    for suffix in SQLITE_SIDE_SUFFIXES {
        let _ = std::fs::remove_file(sidecar_path(db_path, suffix));
    }
    Ok(())
}
