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

#[test]
fn graph_round_trip_preserves_lock_classification() {
    for text in ["database is locked", "database table is locked", "database is busy", "disk I/O error"] {
        let error = backend(&format!("refresh: {text}"));
        let expected = classify_store_error(&error);
        let returned = StoreError::from(graph_data::GraphError::from(error));
        assert_eq!(classify_store_error(&returned), expected);
    }
}

#[test]
fn all_modes_keep_their_diagnostic() {
    for error in [WatchSyncError::LockUnavailable("x".into()), WatchSyncError::Failed("x".into()),
                  WatchSyncError::NotHeld("x".into())] {
        assert_eq!(error.message(), "x");
    }
}
