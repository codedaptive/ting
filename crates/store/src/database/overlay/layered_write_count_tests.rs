// codechi:test zit
//! `LayeredStore::write_count`: the overlay's own count, refused on a stale pin.

mod integration {
    use crate::database::test_store::{file, writer};
    use crate::{LayeredStore, Store, StoreBatch, StoreError};

    #[test]
    fn zit_layered_write_count() {
        let (dir, base) = writer("layered-write-count");
        base.set_metadata("write_count", "9", 1).unwrap();
        let base_path = base.path().to_path_buf();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        assert_eq!(layer.write_count().unwrap(), 0);
        layer.overlay.set_metadata("write_count", "4", 1).unwrap();
        assert_eq!(layer.write_count().unwrap(), 4);
        let base_writer = Store::open_writer(&base_path).unwrap();
        base_writer.write_batch(&StoreBatch { files: &[file("moved.ts", "v1")], ..Default::default() }).unwrap();
        assert!(matches!(layer.write_count(), Err(StoreError::StaleLayer { .. })));
    }
}
