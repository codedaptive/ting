use crate::fixtures::{file, writer};
use graph_api::FileReads;
use graph_data::StoreBatch;
use store_handle::Store;
use store_kit::StoreError;
use store_overlay::LayeredStore;
#[test]
fn a_moving_base_invalidates_reads_until_a_new_pin_is_committed() {
    let (dir, base) = writer("changed-base");
    let other = Store::open_writer(base.path()).unwrap();
    let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
    assert!(layer.all_files().unwrap().is_empty());
    other.write_batch(&StoreBatch { files: &[file("base.ts", "b")], ..Default::default() }).unwrap();
    assert!(matches!(layer.all_files(), Err(graph_data::GraphError::StaleLayer { pinned: Some(_), .. })));
    layer.clear_overlay_removing(&[]).unwrap();
    assert!(matches!(layer.all_files(), Err(graph_data::GraphError::StaleLayer { pinned: None, .. })));
    layer
        .write_batch_pinned(
            &StoreBatch { files: &[file("local.ts", "l")], ..Default::default() },
            other.content_revision().unwrap(),
        )
        .unwrap();
    assert_eq!(layer.all_files().unwrap(), [file("base.ts", "b"), file("local.ts", "l")]);
}

#[test]
fn an_overlay_needs_a_base_and_reader_handles_refuse_writes() {
    let (dir, base) = writer("layer-kind");
    let path = dir.join("overlay.db");
    let index = base.path().to_owned();
    let handle = LayeredStore::create(&path, Box::new(base)).unwrap().into_store();
    handle.begin_index_job(1).unwrap();
    assert_eq!(handle.finish_index_job(&StoreBatch::default(), &[], 2).unwrap().1, 1);
    drop(handle);
    assert!(matches!(Store::open_writer(&path), Err(StoreError::OverlayNeedsBase { .. })));
    assert!(matches!(Store::open_reader(&path), Err(StoreError::OverlayNeedsBase { .. })));
    let reader = || Box::new(Store::open_reader(&index).unwrap());
    assert_eq!(reader().write_count().unwrap(), 0);
    assert!(matches!(LayeredStore::open_reader(&index, reader()), Err(StoreError::NotAnOverlay { .. })));
    let read = LayeredStore::open_reader(&path, reader()).unwrap().into_store();
    assert_eq!(read.write_count().unwrap(), 1);
    assert!(matches!(read.write_batch(&StoreBatch::default()), Err(StoreError::ReadOnly)));
}
