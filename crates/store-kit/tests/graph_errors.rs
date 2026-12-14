use graph_data::GraphError;
use store_kit::StoreError;

#[test]
fn diagnostic_categories() {
    let row = StoreError::Row(store_row::RowError::MissingColumn { column: "node_id" });
    let message = row.to_string();
    assert_eq!(GraphError::from(row), GraphError::InvalidRow(message));
    let busy = StoreError::Kit(persistence_kit::StorageError::BackendError { underlying: "database is locked".into() });
    let message = busy.to_string();
    assert_eq!(GraphError::from(busy), GraphError::Busy(message));
    let other = StoreError::NoIndex { path: "missing.db".into() };
    let message = other.to_string();
    assert_eq!(GraphError::from(other), GraphError::Backend(message));
}

#[test]
fn graph_base_failures_survive_store_operations() {
    use graph_data::LayerId;
    use std::error::Error;
    for error in [
        GraphError::ReadOnly,
        GraphError::ReservedPin,
        GraphError::StaleLayer { layer: LayerId::new("middle"), pinned: Some(7), base: 9 },
        GraphError::Busy("contention".into()),
        GraphError::InvalidRow("row".into()),
        GraphError::Unreadable("counts".into()),
        GraphError::Backend("database".into()),
    ] {
        let store = StoreError::from(error.clone());
        assert_eq!(store.is_busy(), matches!(error, GraphError::Busy(_)));
        match &error {
            GraphError::ReadOnly => assert!(matches!(store, StoreError::ReadOnly)),
            GraphError::ReservedPin => assert!(matches!(store, StoreError::PinBySetMetadata)),
            GraphError::StaleLayer { .. } => assert!(matches!(store, StoreError::StaleLayer { .. })),
            _ => {
                assert_eq!(store.to_string(), error.to_string());
                assert_eq!(store.source().unwrap().to_string(), error.to_string());
            }
        }
        assert_eq!(GraphError::from(store), error);
    }
}

#[test]
fn sync_contention_requires_a_backend_lock() {
    use persistence_kit::StorageError;
    for text in ["database table is locked", "database is busy", "database is locked", "disk I/O error"] {
        let error = StoreError::Kit(StorageError::BackendError { underlying: format!("write: {text}") });
        assert_eq!(error.is_busy(), text == "database is locked");
        assert_eq!(error.is_lock_contention(), text != "disk I/O error");
        assert_eq!(matches!(GraphError::from(error), GraphError::Busy(_)), text != "disk I/O error");
        let constraint = StoreError::Kit(StorageError::ConstraintViolation { detail: text.into() });
        assert!(!constraint.is_lock_contention());
        assert!(matches!(GraphError::from(constraint), GraphError::Backend(_)));
    }
}
