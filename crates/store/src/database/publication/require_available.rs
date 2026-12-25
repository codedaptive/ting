use std::path::Path;

use crate::database::base::file_error::file_error;
use crate::location::{remove_database_files, search_index_file_path, search_index_files};
use crate::StoreError;

pub(super) fn require_available(dest: &Path) -> Result<(), StoreError> {
    if dest.try_exists().map_err(|e| file_error(dest, e))? {
        return Err(StoreError::LayerExists { path: dest.to_path_buf() });
    }
    let search = search_index_file_path(dest);
    for leftover in search_index_files(&search).map_err(|e| file_error(&search, e))? {
        remove_database_files(&leftover).map_err(|e| file_error(&leftover, e))?;
    }
    Ok(())
}
