use std::path::Path;

use crate::database::StoreError;

use super::database_path_in::database_path_in;
use super::is_sqlite_sized::is_sqlite_sized;
use super::status_probe_schema::status_probe_schema;

pub fn status_is_initialized_in(project_root: &Path, folder: Option<&str>) -> Result<bool, StoreError> {
    let path = database_path_in(project_root, folder);
    if !std::fs::metadata(&path).is_ok_and(|metadata| is_sqlite_sized(metadata.is_file(), metadata.len())) {
        return Ok(false);
    }
    match status_probe_schema(&path) {
        Ok(version) => Ok(version != Some(0)),
        Err(error) if error.is_busy() => Err(error),
        Err(error) => Ok(!error.is_not_a_database()),
    }
}
