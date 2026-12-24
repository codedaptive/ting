use std::path::Path;

use crate::database::base::file_error::file_error;
use crate::StoreError;

pub(super) fn require_available(target: &Path) -> Result<(), StoreError> {
    if target.try_exists().map_err(|e| file_error(target, e))? {
        return Err(StoreError::LayerExists { path: target.to_path_buf() });
    }
    Ok(())
}
