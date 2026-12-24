use std::path::Path;

use crate::database::base::file_error::file_error;
use crate::location::{search_index_file_path, search_index_files};
use crate::StoreError;

pub(super) fn require_available(dest: &Path) -> Result<(), StoreError> {
    if dest.try_exists().map_err(|e| file_error(dest, e))? {
        return Err(StoreError::LayerExists { path: dest.to_path_buf() });
    }
    let search = search_index_file_path(dest);
    let leftovers = search_index_files(&search).map_err(|e| file_error(&search, e))?;
    match leftovers.into_iter().next() {
        Some(path) => Err(StoreError::LayerExists { path }),
        None => Ok(()),
    }
}
