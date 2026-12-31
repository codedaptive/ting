// codechi:test zit
use crate::{IndexWrite, LayeredStore};

#[test]
fn layered_store_implements_index_write() {
    fn accepts_index_write<T: IndexWrite>() {}
    accepts_index_write::<LayeredStore>();
}

mod integration {
    use crate::database::test_store::writer;
    use crate::schema::{BASE_CONTENT_EPOCH_KEY, BASE_CONTENT_REVISION_KEY};
    use crate::{LayeredStore, MetadataWrites, Store, StoreError};

    #[test]
    fn zit_metadata_write_only_changes_overlay() {
        let (dir, base) = writer("write-local-metadata");
        base.set_metadata("example", "base", 1).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        MetadataWrites::set_metadata(&layer, "example", "overlay", 2).unwrap();
        let base = Store::open_reader(layer.base.layer_id().path()).unwrap();
        assert_eq!(base.metadata("example").unwrap(), Some("base".into()));
        assert_eq!(layer.overlay.metadata("example").unwrap(), Some("overlay".into()));
    }

    #[test]
    fn zit_metadata_write_refuses_the_pin() {
        for (case, key) in [
            ("layer", BASE_CONTENT_REVISION_KEY),
            ("layer", BASE_CONTENT_EPOCH_KEY),
            ("into_store", BASE_CONTENT_REVISION_KEY),
            ("into_store", BASE_CONTENT_EPOCH_KEY),
            ("into_store ordinary key", "example"),
        ] {
            let (dir, base) = writer("refuse-pin-metadata");
            base.set_metadata("example", "base", 1).unwrap();
            let base_path = base.path().to_path_buf();
            let pin = (key == BASE_CONTENT_REVISION_KEY).then(|| base.content_revision().unwrap().to_string());
            let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
            if case == "into_store ordinary key" {
                let store = layer.into_store();
                store.set_metadata("example", "overlay", 2).unwrap();
                assert_eq!(store.metadata("example").unwrap(), Some("overlay".into()), "{case}");
                let base = Store::open_reader(&base_path).unwrap();
                assert_eq!(base.metadata("example").unwrap(), Some("base".into()), "{case}: base unchanged");
                continue;
            }
            let (result, after) = if case == "layer" {
                let result = MetadataWrites::set_metadata(&layer, key, "999", 2);
                (result, layer.own_metadata(key).unwrap())
            } else {
                let store = layer.into_store();
                let result = store.set_metadata(key, "999", 2);
                (result, store.metadata(key).unwrap())
            };
            let error = result.expect_err(&format!("{case}: pin write must be refused"));
            assert!(matches!(error, StoreError::PinBySetMetadata), "{case}");
            assert_eq!(after, pin, "{case}: {key} unchanged");
        }
    }
}
