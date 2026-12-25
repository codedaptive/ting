use std::path::Path;

use super::is_foreign_store_file_in::is_foreign_store_file_in;

pub fn is_foreign_store_file(db_path: &Path) -> bool {
    std::fs::symlink_metadata(db_path).is_ok_and(|metadata| !metadata.is_file() && !metadata.is_symlink())
        || is_foreign_store_file_in(db_path, true)
}
