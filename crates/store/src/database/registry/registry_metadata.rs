use std::fs::Metadata;
use std::io::ErrorKind;
use std::path::Path;

use crate::database::base::file_error::file_error;
use crate::StoreError;

pub(super) fn registry_metadata(path: &Path) -> Result<Metadata, StoreError> {
    std::fs::metadata(path).map_err(|error| match error.kind() {
        ErrorKind::NotFound => StoreError::NoIndex { path: path.to_owned() },
        _ => file_error(path, error),
    })
}
