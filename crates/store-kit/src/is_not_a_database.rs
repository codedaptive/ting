//! `StoreError::is_not_a_database`: recognize SQLite's NOTADB failure through the Kit.

use persistence_kit::StorageError;

use crate::store_error::StoreError;

impl StoreError {
    /// True only for a Kit backend error containing SQLite's NOTADB message: SQLite's own, or the one `kit_open_error`
    /// makes from the EE Kit's key refusal on a foreign file. The Kit flattens SQLite error codes to text and may
    /// prefix the message with its operation.
    pub fn is_not_a_database(&self) -> bool {
        match self {
            StoreError::Kit(StorageError::BackendError { underlying }) => underlying.contains("file is not a database"),
            _ => false,
        }
    }
}
