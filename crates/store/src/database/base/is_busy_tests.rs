// codechi:test zit
//! `StoreError::is_busy`: SQLite's busy message, wherever the Kit puts it, and nothing else.

use std::path::PathBuf;

use persistence_kit::StorageError;

use crate::database::StoreError;

fn backend(text: &str) -> StoreError {
    StoreError::Kit(StorageError::BackendError {
        underlying: text.into(),
    })
}

#[test]
fn the_busy_message_is_busy() {
    assert!(backend("database is locked").is_busy());
    assert!(backend("begin: database is locked").is_busy());
}

#[test]
fn other_failures_are_not() {
    assert!(!backend("disk I/O error").is_busy());
    assert!(!StoreError::Kit(StorageError::ConstraintViolation {
        detail: "database is locked".into()
    })
    .is_busy());
    assert!(!StoreError::ReadOnly.is_busy());
    assert!(!StoreError::NoIndex {
        path: PathBuf::from("/p")
    }
    .is_busy());
}
