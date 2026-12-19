use std::path::Path;

use super::StoreError;

pub(super) fn reader_open_error(path: &Path, error: StoreError) -> StoreError {
    match error {
        error if error.is_not_a_database() => StoreError::SchemaVersion {
            found: 0,
            expected: crate::schema::STORE_SCHEMA_VERSION,
        },
        error if error.is_busy() => error,
        StoreError::Kit(error) => StoreError::Unreadable {
            path: path.to_path_buf(),
            reason: error.to_string(),
        },
        error => error,
    }
}
