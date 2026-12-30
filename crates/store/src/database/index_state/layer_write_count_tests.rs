// codechi:test zit
mod integration {
    use crate::test_dir::TestDir;
    use crate::{Store, StoreError};

    #[test]
    fn zit_layer_write_count() {
        let dir = TestDir::new("layer-write-count");
        let path = dir.join("index.db");
        let missing = Store::layer_write_count(&path);
        assert!(
            matches!(&missing, Err(StoreError::NoIndex { path: named }) if *named == path),
            "{missing:?}"
        );
        assert!(!path.exists());
        drop(Store::open_writer(&path).unwrap());
        assert_eq!(Store::layer_write_count(&path).unwrap(), 0);
    }

    #[test]
    fn zit_layer_write_count_refuses_another_format() {
        use crate::schema::STORE_SCHEMA_VERSION;
        use persistence_kit::Storage;

        let dir = TestDir::new("layer-write-count-format");
        for (name, version) in [
            ("newer", STORE_SCHEMA_VERSION + 1),
            ("older", STORE_SCHEMA_VERSION - 1),
        ] {
            let path = dir.join(&format!("{name}.db"));
            let kit = crate::database::kit_storage(&path, 1.0).unwrap();
            let mut schema = crate::schema::store_schema();
            schema.version = version;
            kit.open(&schema).unwrap();
            drop(kit);
            assert!(
                matches!(
                    Store::layer_write_count(&path),
                    Err(StoreError::SchemaVersion { found, expected })
                        if found == version && expected == STORE_SCHEMA_VERSION
                ),
                "{name}"
            );
        }
    }
}
