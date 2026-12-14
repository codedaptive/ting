//! `classify_store_error`: whether a store error is another writer holding the index.

use super::WatchSyncError;
use graph_data::GraphError;

/// A sync retries writer contention separately from other failures.
pub fn classify_store_error(error: &GraphError) -> WatchSyncError {
    let message = error.to_string();
    if matches!(error, GraphError::Busy(_)) {
        WatchSyncError::LockUnavailable(message)
    } else {
        WatchSyncError::Failed(message)
    }
}
