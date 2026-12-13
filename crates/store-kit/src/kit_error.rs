//! `kit_error`: a PersistenceKit error raised while opening the index, as a `StoreError`.

use std::path::Path;

use persistence_kit::StorageError;

use crate::store_error::StoreError;
use crate::wsl::to_wsl_shared_index_error;

/// `StoreError::Wsl` when `err` is a SQLite I/O error on a `.ccting` index on a Windows drive under WSL (the
/// fork's guidance), otherwise `StoreError::Kit(err)`.
pub fn kit_error(err: StorageError, path: &Path) -> StoreError {
    match to_wsl_shared_index_error(&err, path, None) {
        Some(wsl) => StoreError::Wsl(wsl),
        None => StoreError::Kit(err),
    }
}
