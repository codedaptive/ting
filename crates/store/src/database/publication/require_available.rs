use std::path::Path;

use crate::database::base::file_error::file_error;
use crate::location::remove_store_file_remnants;
use crate::StoreError;

pub(super) fn require_available(dest: &Path) -> Result<(), StoreError> {
    if dest.try_exists().map_err(|e| file_error(dest, e))? {
        return Err(StoreError::LayerExists { path: dest.to_path_buf() });
    }
    remove_store_file_remnants(dest).map_err(|e| file_error(dest, e))
}
