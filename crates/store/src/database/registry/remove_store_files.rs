use std::path::{Path, PathBuf};

use crate::database::base::file_error::file_error;
use crate::location::{remove_database_files, search_index_files};
use crate::StoreError;

pub(super) fn remove_store_files(file: &Path, search: &Path) -> Result<(), StoreError> {
    let tiers = search_index_files(search).map_err(|error| file_error(search, error))?;
    for path in [file, search].into_iter().chain(tiers.iter().map(PathBuf::as_path)) {
        remove_database_files(path).map_err(|error| file_error(path, error))?;
    }
    Ok(())
}
