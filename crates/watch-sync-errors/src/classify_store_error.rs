//! `classify_store_error`: whether a store error is another writer holding the index.

use super::WatchSyncError;
use store_kit::StoreError;

/// A sync retries writer contention separately from other failures.
pub fn classify_store_error(error: &StoreError) -> WatchSyncError {
    let message = error.to_string();
    if error.is_lock_contention() {
        WatchSyncError::LockUnavailable(message)
    } else {
        WatchSyncError::Failed(message)
    }
}
