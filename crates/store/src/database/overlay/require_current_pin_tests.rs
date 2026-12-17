// codechi:test zit
//! `LayeredStore::require_current_pin`: current only while the pin equals the base's content revision.

mod integration {
    use crate::database::test_store::{file, writer};
    use crate::database::{IndexLayer, Store, StoreBatch, StoreError};
    use crate::{LayerId, LayeredStore};

    #[test]
    fn zit_a_matching_pin_is_current() {
        let (dir, base) = writer("pin-current");
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        assert!(layer.require_current_pin().is_ok());
    }

    #[test]
    fn zit_another_pin_is_stale_with_both_revisions() {
        let (dir, base) = writer("pin-other");
        base.write_batch(&StoreBatch { files: &[file("a.ts", "a")], ..Default::default() }).unwrap();
        let revision = base.content_revision().unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.write_batch_pinned(&StoreBatch::default(), revision + 1).unwrap();
        assert!(matches!(layer.require_current_pin(),
            Err(StoreError::StaleLayer { layer, pinned: Some(p), base: b })
                if layer == LayerId::new(dir.join("overlay.db")) && p == revision + 1 && b == revision));
    }

    #[test]
    fn zit_no_pin_is_stale() {
        let (dir, base) = writer("pin-none");
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let revision = IndexLayer::content_revision(layer.base.as_ref()).unwrap();
        layer.clear_overlay_removing(&[]).unwrap();
        assert!(matches!(layer.require_current_pin(),
            Err(StoreError::StaleLayer { layer, pinned: None, base: b })
                if layer == LayerId::new(dir.join("overlay.db")) && b == revision));
    }

    #[test]
    fn zit_three_deep_middle_behind_names_middle() {
        let (dir, base) = writer("pin-middle-behind");
        let base_path = base.path().to_path_buf();
        let old = base.content_revision().unwrap();
        let middle_path = dir.join("middle.db");
        let middle = LayeredStore::create(&middle_path, Box::new(base)).unwrap();
        let top = LayeredStore::create(&dir.join("top.db"), Box::new(middle)).unwrap();

        let base_writer = Store::open_writer(&base_path).unwrap();
        base_writer.write_batch(&StoreBatch {
            files: &[file("changed.ts", "base")],
            ..Default::default()
        }).unwrap();
        let new = base_writer.content_revision().unwrap();
        assert_ne!(old, new);
        assert!(matches!(top.require_current_pin(),
            Err(StoreError::StaleLayer { layer, pinned: Some(p), base: b })
                if layer == LayerId::new(&middle_path) && p == old && b == new));
    }

    #[test]
    fn zit_three_deep_top_behind_names_top() {
        let (dir, base) = writer("pin-top-behind");
        let base_path = base.path().to_path_buf();
        let middle_path = dir.join("middle.db");
        let top_path = dir.join("top.db");
        let middle = LayeredStore::create(&middle_path, Box::new(base)).unwrap();
        let old = middle.content_revision().unwrap();
        let top = LayeredStore::create(&top_path, Box::new(middle)).unwrap();

        let middle_writer = LayeredStore::open(
            &middle_path,
            Box::new(Store::open_reader(&base_path).unwrap()),
        ).unwrap();
        crate::FileWrites::write_batch(&middle_writer, &StoreBatch {
            files: &[file("changed.ts", "middle")],
            ..Default::default()
        }).unwrap();
        let new = middle_writer.content_revision().unwrap();
        assert_ne!(old, new);
        assert!(matches!(top.require_current_pin(),
            Err(StoreError::StaleLayer { layer, pinned: Some(p), base: b })
                if layer == LayerId::new(&top_path) && p == old && b == new));
    }
}
