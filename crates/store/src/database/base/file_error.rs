use std::path::Path;

use crate::StoreError;

pub(in crate::database) fn file_error(path: &Path, error: std::io::Error) -> StoreError {
    StoreError::Unreadable { path: path.to_owned(), reason: error.to_string() }
}
