use std::fs::OpenOptions;
use std::path::Path;

use super::file_error::file_error;
use crate::StoreError;

pub(crate) fn sync_file(file: &Path) -> Result<(), StoreError> {
    OpenOptions::new()
        .write(true)
        .open(file)
        .and_then(|handle| handle.sync_all())
        .map_err(|e| file_error(file, e))
}
