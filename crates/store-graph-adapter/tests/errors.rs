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
