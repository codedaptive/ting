// codechi:test zit
mod integration {
    use crate::database::search::content_revision_key::CONTENT_REVISION_KEY;
    use crate::database::test_store::{file, seeded, writer};
    use crate::database::writes::delete_metadata::delete_metadata;
    use crate::database::writes::upsert_metadata::upsert_metadata;
    use crate::database::{IndexLayer, Store, StoreBatch, StoreError};
    use crate::schema::{BASE_CONTENT_EPOCH_KEY, CONTENT_EPOCH_KEY};
    use crate::{LayerId, LayeredStore};

    #[test]
    fn zit_a_matching_pin_requires_matching_epochs() {
        for (case, recorded, actual, current) in [
            ("current", Some("a"), Some("a"), true),
            ("replacement", Some("a"), Some("b"), false),
            ("legacy", None, None, true),
            ("legacy-layer", None, Some("b"), false),
            ("legacy-base", Some("a"), None, false),
        ] {
            let (dir, base) = seeded(case);
            let revision = base.content_revision().unwrap();
            let path = dir.join("overlay.db");
            let layer = LayeredStore::create(&path, Box::new(base)).unwrap();
            let set_epoch = |store: &Store, key: &str, value: Option<&str>| match value {
                Some(epoch) => upsert_metadata(store.rows().as_ref(), key, epoch, 1).unwrap(),
                None => delete_metadata(store.rows().as_ref(), key).unwrap(),
            };
            set_epoch(&layer.overlay, BASE_CONTENT_EPOCH_KEY, recorded);
            drop(layer);
            let (_other_dir, other) = seeded("pin-equal-revision");
            upsert_metadata(other.rows().as_ref(), CONTENT_REVISION_KEY, &revision.to_string(), 1).unwrap();
            set_epoch(&other, CONTENT_EPOCH_KEY, actual);
            let reopened = LayeredStore::open(&path, Box::new(other)).unwrap();
            let result = reopened.require_current_pin();
            if current {
                assert!(result.is_ok(), "{case}: {result:?}");
            } else {
                assert!(matches!(result,
                    Err(StoreError::StaleLayer { layer, pinned: Some(p), base })
                        if layer == LayerId::new(&path) && p == revision && base == revision), "{case}");
            }
        }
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
