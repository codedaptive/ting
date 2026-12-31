use std::path::Path;

use super::store_error::StoreError;
use crate::location::INSTALL_KEY_FILE;

pub(super) fn drop_unreadable_restored_key<T>(
    path: &Path,
    open: impl FnOnce() -> Result<T, StoreError>,
) -> Result<T, StoreError> {
    let key = path.with_file_name(INSTALL_KEY_FILE);
    let has_key = || std::fs::symlink_metadata(&key).is_ok_and(|metadata| metadata.is_file());
    let had_key = has_key();
    open().inspect_err(|error| {
        if !had_key && error.is_not_a_database() && has_key() {
            let _ = std::fs::remove_file(&key);
        }
    })
}
