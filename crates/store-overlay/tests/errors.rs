use graph_api::*;
use graph_data::GraphError;
use shared::test_support::TempDir;
use store_overlay::LayeredStore;
use store_handle::Store;

#[test]
fn read_only_overlay() {
    let dir = TempDir::new("graph-errors");
    let path = dir.join("base.db");
    let writer = Store::open_writer(&path).unwrap();
    let overlay = dir.join("overlay.db");
    drop(LayeredStore::create(&overlay, Box::new(writer)).unwrap());
    let reader = Store::open_reader(&path).unwrap();
    contract::reject_writes(&LayeredStore::open_reader(&overlay, Box::new(reader)).unwrap());
}

#[test]
fn reserved_and_stale_pin() {
    let dir = TempDir::new("graph-pin");
    let base = Store::open_writer(&dir.join("base.db")).unwrap();
    let path = dir.join("overlay.db");
    let stack = LayeredStore::create(&path, Box::new(base)).unwrap();
    assert_eq!(stack.set_metadata(store_schema::BASE_CONTENT_REVISION_KEY, "0", 1), Err(GraphError::ReservedPin));
    stack.clear_overlay_removing(&[]).unwrap();
    assert!(
        matches!(stack.all_files(), Err(GraphError::StaleLayer { layer, pinned: None, .. }) if layer.path() == path)
    );
}
