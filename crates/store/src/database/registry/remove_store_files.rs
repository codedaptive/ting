use std::path::Path;

use crate::database::base::file_error::file_error;
use crate::location::remove_database_files;
use crate::StoreError;

pub(super) fn remove_store_files(file: &Path, search: &Path) -> Result<(), StoreError> {
    for path in [file, search] {
        remove_database_files(path).map_err(|error| file_error(path, error))?;
    }
    Ok(())
}
