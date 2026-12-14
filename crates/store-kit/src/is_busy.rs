//! `StoreError::is_busy`: whether a store call failed because another connection held SQLite's lock.

use persistence_kit::StorageError;

use crate::store_error::StoreError;

/// SQLite's message for `SQLITE_BUSY`, which the Kit's SQLite binding passes on and PersistenceKit wraps as
/// `StorageError::BackendError { underlying }` (the Kit has no error kind of its own for it, and no Kit change is
/// made). The Kit prefixes some messages with what it was doing, so this is matched
/// anywhere in the text.
const SQLITE_BUSY_MESSAGE: &str = "database is locked";

impl StoreError {
    /// Include shared-cache table locks and explicit busy diagnostics when classifying a sync.
    pub fn is_lock_contention(&self) -> bool {
        self.is_busy() || matches!(self, Self::Kit(StorageError::BackendError { underlying })
            if underlying.contains("database table is locked") || underlying.contains("database is busy"))
    }

    /// True when the Kit's backend error carries SQLite's busy message: another connection held SQLite's lock,
    /// usually past the store's busy timeout (`Store::open_writer_with_busy_timeout`), though SQLite may also give
    /// up early to avoid a deadlock. The call may be retried once the other writer is done. False for every other
    /// failure. A caller retrying with backoff tests this rather than the message.
    pub fn is_busy(&self) -> bool {
        match self {
            StoreError::Graph(graph_data::GraphError::Busy(_)) => true,
            StoreError::Kit(StorageError::BackendError { underlying }) => underlying.contains(SQLITE_BUSY_MESSAGE),
            _ => false,
        }
    }
}
