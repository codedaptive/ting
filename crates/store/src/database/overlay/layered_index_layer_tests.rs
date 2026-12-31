// codechi:test zit
mod integration {
    use crate::database::test_store::{file, writer};
    use crate::database::{IndexLayer, Store, StoreBatch, StoreError};
    use crate::{LayerId, LayeredStore};

    #[test]
    fn zit_current_layer_has_overlay_path_and_latest_base_file_time() {
        let (dir, base) = writer("overlay-layer-identity");
        let mut a = file("a.ts", "a");
        a.indexed_at = 17;
        let mut b = file("b.ts", "b");
        b.indexed_at = 91;
        base.write_batch(&StoreBatch { files: &[a, b], ..Default::default() }).unwrap();
        let path = dir.join("overlay.db");
        let layer = LayeredStore::create(&path, Box::new(base)).unwrap();
        assert_eq!(layer.layer_id().path(), path);
        assert_eq!(layer.last_indexed_at().unwrap(), Some(91));
    }

    macro_rules! stale_check {
        ($name:ident, $method:ident) => {
            #[test]
            fn $name() {
                let (dir, base) = writer(stringify!($name));
                let base_path = base.path().to_path_buf();
                let old = base.content_revision().unwrap();
                let path = dir.join("overlay.db");
                let layer = LayeredStore::create(&path, Box::new(base)).unwrap();
                let writer = Store::open_writer(&base_path).unwrap();
                writer.write_batch(&StoreBatch { files: &[file("changed.ts", "v1")], ..Default::default() }).unwrap();
                let new = writer.content_revision().unwrap();
                assert_ne!(old, new);
                assert!(matches!(IndexLayer::$method(&layer),
                    Err(StoreError::StaleLayer { layer: l, pinned: Some(p), base: b })
                        if l == LayerId::new(&path) && p == old && b == new));
                assert_eq!(layer.layer_id().path(), path);
                layer.clear_overlay_removing(&[]).unwrap();
                assert!(matches!(IndexLayer::$method(&layer),
                    Err(StoreError::StaleLayer { layer: l, pinned: None, base: b })
                        if l == LayerId::new(&path) && b == new));
                layer.write_batch_pinned(&StoreBatch::default(), new).unwrap();
                assert!(IndexLayer::$method(&layer).is_ok());
            }
        };
    }

    stale_check!(zit_content_revision_refuses_stale_and_unpinned_layers, content_revision);
    stale_check!(zit_revision_refuses_stale_and_unpinned_layers, revision);
    stale_check!(zit_last_indexed_at_refuses_stale_and_unpinned_layers, last_indexed_at);
}
