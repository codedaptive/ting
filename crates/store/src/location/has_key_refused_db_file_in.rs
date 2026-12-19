use std::path::Path;

use crate::database::kit_admission;
use crate::database::kit_refused_foreign_file;
use crate::database::StoreError;
use crate::database::READER_BUSY_TIMEOUT_SECS;

use super::database_path_in::database_path_in;

pub fn has_key_refused_db_file_in(project_root: &Path, folder: Option<&str>) -> bool {
    let path = database_path_in(project_root, folder);
    if !std::fs::metadata(&path).is_ok_and(|metadata| metadata.is_file() && metadata.len() > 0) {
        return false;
    }
    match kit_admission(&path, READER_BUSY_TIMEOUT_SECS) {
        Err(StoreError::Kit(error)) => kit_refused_foreign_file(&error, &path),
        _ => false,
    }
}
