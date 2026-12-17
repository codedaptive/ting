// codechi:test zit
//! `LayeredStore::begin_index_job`: the overlay is marked, the base is not; a read-only layer is refused.

mod integration {
    use crate::database::test_store::writer;
    use crate::{IndexCompletion, LayeredStore, Store, StoreError};

    #[test]
    fn zit_layered_begin_index_job() {
        let (dir, base) = writer("layered-begin-index-job");
        let base_path = base.path().to_path_buf();
        let overlay_path = dir.join("overlay.db");
        let layer = LayeredStore::create(&overlay_path, Box::new(base)).unwrap();
        layer.begin_index_job(31).unwrap();
        assert_eq!(layer.overlay.metadata("index_incomplete").unwrap().as_deref(), Some("31"));
        assert_eq!(layer.completion().unwrap(), IndexCompletion::Incomplete);
        let base = Store::open_reader(&base_path).unwrap();
        assert_eq!(base.metadata("index_incomplete").unwrap(), None);
        assert_eq!(base.completion().unwrap(), IndexCompletion::Unrecorded);
        drop(layer);
        let read_only = LayeredStore::open_reader(&overlay_path, Box::new(base)).unwrap();
        assert!(matches!(read_only.begin_index_job(32), Err(StoreError::ReadOnly)));
    }
}
