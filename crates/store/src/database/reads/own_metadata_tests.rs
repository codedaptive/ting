// codechi:test zit
mod integration {
    use crate::database::test_store::writer;
    use crate::LayeredStore;

    #[test]
    fn zit_own_metadata_reads_the_write_layer() {
        let (dir, base) = writer("store-own-metadata");
        base.set_metadata("base-only", "base", 1).unwrap();
        base.set_metadata("both", "base", 1).unwrap();
        assert_eq!(base.own_metadata("base-only").unwrap().as_deref(), Some("base"));
        assert_eq!(base.own_metadata("base-only").unwrap(), base.metadata("base-only").unwrap());
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
        handle.set_metadata("both", "overlay", 1).unwrap();
        for (key, expected) in [("base-only", None), ("both", Some("overlay"))] {
            assert_eq!(handle.own_metadata(key).unwrap().as_deref(), expected, "{key}");
        }
    }
}
