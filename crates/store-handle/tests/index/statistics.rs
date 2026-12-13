use crate::rows::search_node;
use crate::temp_dir::TempDir;
use store_handle::Store;
use store_kit::StoreError;
use store_types::StoreBatch;

#[test]
fn pending_counts_refuse_reads_until_filled() {
    let dir = TempDir::new("cold-totals");
    let store = Store::open_writer(&dir.index()).unwrap();
    let nodes = [search_node("n1", "alpha", "a.rs")];
    store.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
    assert!(matches!(store.search_totals(&[]), Err(StoreError::Unreadable { .. })));
    assert!(matches!(store.term_document_counts(&["alpha"], &[]), Err(StoreError::Unreadable { .. })));
    assert!(matches!(store.prefix_document_counts(&["alp"], &[]), Err(StoreError::Unreadable { .. })));

    store.fill_search_counts().unwrap();
    let nodes = [search_node("n2", "alpha", "b.rs")];
    store.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
    assert_eq!(store.term_document_counts(&["alpha"], &[]).unwrap()["alpha"], 2);
    assert_eq!(store.prefix_document_counts(&["alp"], &["b.rs"]).unwrap()["alp"], 1);
    let nodes = [search_node("n1", "beta", "a.rs")];
    store.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
    let counts = store.term_document_counts(&["alpha", "beta"], &[]).unwrap();
    assert_eq!((counts["alpha"], counts["beta"]), (1, 1));
}
