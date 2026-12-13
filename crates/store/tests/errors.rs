use graph_api::*;
use shared::test_support::TempDir;
use store::{LayeredStore, Store};

#[test]
fn read_only_and_unbuilt_counts() {
    let dir = TempDir::new("graph-errors");
    let path = dir.join("base.db");
    let writer = Store::open_writer(&path).unwrap();
    assert!(matches!(StatsReads::search_totals(&writer, &[]), Err(GraphError::Unreadable(_))));
    let reader = Store::open_reader(&path).unwrap();
    assert_eq!(FileWrites::write_batch(&reader, &StoreBatch::default()), Err(GraphError::ReadOnly));
    assert_eq!(FileWrites::delete_file_rows(&reader, "missing"), Err(GraphError::ReadOnly));
    assert_eq!(FileWrites::replace_file_rows(&reader, &[], &StoreBatch::default()), Err(GraphError::ReadOnly));
    assert_eq!(EdgeWrites::delete_edges_by_key(&reader, &[]), Err(GraphError::ReadOnly));
    assert_eq!(MetadataWrites::set_metadata(&reader, "key", "value", 1), Err(GraphError::ReadOnly));
    assert_eq!(ReferenceWrites::delete_references_by_key(&reader, &[]), Err(GraphError::ReadOnly));
    assert_eq!(SynthesisWrites::replace_synthesized_edges(&reader, &[], &[]), Err(GraphError::ReadOnly));
}

#[test]
fn reserved_and_stale_pin() {
    let dir = TempDir::new("graph-pin");
    let base = Store::open_writer(&dir.join("base.db")).unwrap();
    let path = dir.join("overlay.db");
    let stack = LayeredStore::create(&path, Box::new(base)).unwrap();
    assert_eq!(stack.set_metadata(store::schema::BASE_CONTENT_REVISION_KEY, "0", 1), Err(GraphError::ReservedPin));
    stack.clear_overlay_removing(&[]).unwrap();
    assert!(matches!(stack.all_files(), Err(GraphError::StaleLayer { layer, pinned: None, .. }) if layer == path));
}

#[test]
fn diagnostic_categories() {
    use store::StoreError;
    use store_graph_adapter::bridge::graph_error;
    let row = StoreError::Row(store::row::RowError::MissingColumn { column: "node_id" });
    let message = row.to_string();
    assert_eq!(graph_error(row), GraphError::InvalidRow(message));
    let busy = StoreError::Kit(persistence_kit::StorageError::BackendError { underlying: "database is locked".into() });
    let message = busy.to_string();
    assert_eq!(graph_error(busy), GraphError::Busy(message));
    let other = StoreError::NoIndex { path: "missing.db".into() };
    let message = other.to_string();
    assert_eq!(graph_error(other), GraphError::Backend(message));
}
