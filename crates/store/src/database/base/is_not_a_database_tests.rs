// codechi:test zit
//! `StoreError::is_not_a_database`: SQLite's NOTADB message, wherever the Kit puts it, and nothing else.

use std::path::PathBuf;

use persistence_kit::StorageError;

use crate::database::StoreError;

fn backend(text: &str) -> StoreError {
    StoreError::Kit(StorageError::BackendError {
        underlying: text.into(),
    })
}

#[test]
fn the_not_a_database_message_is_not_a_database() {
    assert!(backend("file is not a database").is_not_a_database());
    assert!(backend("sqlite pragmas: file is not a database").is_not_a_database());
}

#[test]
fn other_failures_are_not() {
    assert!(!backend("database is locked").is_not_a_database());
    assert!(!backend("sqlite pragmas: database disk image is malformed").is_not_a_database());
    assert!(!StoreError::Kit(StorageError::ConstraintViolation {
        detail: "file is not a database".into()
    })
    .is_not_a_database());
    assert!(!StoreError::ReadOnly.is_not_a_database());
    assert!(!StoreError::NoIndex {
        path: PathBuf::from("/p")
    }
    .is_not_a_database());
    assert!(!StoreError::Unreadable {
        path: PathBuf::from("/p"),
        reason: "file is not a database".into()
    }
    .is_not_a_database());
}
