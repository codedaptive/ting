//! `classify_store_error`: whether a store error is another writer holding the index.

use persistence_kit::StorageError;

use super::WatchSyncError;
use store_kit::StoreError;

/// Lock texts the store's `is_busy` does not cover: `SQLITE_LOCKED`'s "database table is locked" (a table lock inside
/// one connection's shared cache), and "database is busy". Both name another writer, not a broken index.
const OTHER_LOCK_TEXTS: [&str; 2] = ["database table is locked", "database is busy"];

/// Maps a sync's store error to `LockUnavailable` or `Failed`. Contention is the store's busy error
/// (`StoreError::is_busy`: another connection held SQLite's write lock past the writer's busy timeout) or one of the
/// other lock texts; every other error is a plain failure. The project writer lock (`writer.pid`, the server's) is
/// not something the store checks, so another process holding it does not surface here at all.
pub fn classify_store_error(error: &StoreError) -> WatchSyncError {
    let message = error.to_string();
    let other_lock = matches!(
        error,
        StoreError::Kit(StorageError::BackendError { underlying })
            if OTHER_LOCK_TEXTS.iter().any(|text| underlying.contains(text))
    );
    if error.is_busy() || other_lock {
        WatchSyncError::LockUnavailable(message)
    } else {
        WatchSyncError::Failed(message)
    }
}
