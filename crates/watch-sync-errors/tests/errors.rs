use persistence_kit::StorageError;

use watch_sync_errors::{classify_store_error, WatchSyncError};
use store_kit::StoreError;

fn backend(text: &str) -> StoreError {
    StoreError::Kit(StorageError::BackendError { underlying: text.into() })
}

#[test]
fn sqlites_busy_and_locked_are_contention() {
    for text in ["begin: database is locked", "database is locked", "database table is locked", "database is busy"] {
        let classified = classify_store_error(&backend(text));
        assert!(matches!(&classified, WatchSyncError::LockUnavailable(m) if m.contains(text)), "{text}: {classified:?}");
    }
}

#[test]
fn the_lock_text_in_a_non_backend_error_is_a_failure() {
    let constraint = StoreError::Kit(StorageError::ConstraintViolation { detail: "database table is locked".into() });
    assert!(matches!(classify_store_error(&constraint), WatchSyncError::Failed(_)));
}

#[test]
fn every_other_error_is_a_failure() {
    assert!(matches!(classify_store_error(&backend("disk I/O error")), WatchSyncError::Failed(_)));
    assert!(matches!(classify_store_error(&StoreError::ReadOnly), WatchSyncError::Failed(_)));
}
