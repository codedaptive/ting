use std::io;
use std::path::Path;

use super::sidecar_path::sidecar_path;
use super::{classify_db_file, DbFileKind};

pub(super) fn is_foreign_store_file_in(db_path: &Path, may_open: bool) -> bool {
    let metadata = match std::fs::symlink_metadata(db_path) {
        Ok(metadata) => metadata,
        Err(error) => return error.kind() != io::ErrorKind::NotFound,
    };
    if !metadata.is_file() {
        return false;
    }
    let holds_rows = |side: &str| match std::fs::symlink_metadata(sidecar_path(db_path, side)) {
        Ok(side) => !side.is_file() || side.len() > 0,
        Err(error) => error.kind() != io::ErrorKind::NotFound,
    };
    if ["-journal", "-wal"].iter().any(|side| holds_rows(side)) {
        return true;
    }
    if metadata.len() == 0 {
        return false;
    }
    !may_open || !matches!(classify_db_file(db_path), Ok(DbFileKind::StoreVersion(_)))
}
