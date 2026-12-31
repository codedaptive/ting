// codechi:test zit
mod integration {
    use crate::database::test_store::writer;
    use crate::MetadataWrites;

    #[test]
    fn zit_set_metadata_writes_a_readable_value() {
        let (_dir, store) = writer("layer-metadata-write");
        let writer: &dyn MetadataWrites = &store;
        writer.set_metadata("layer-key", "layer-value", 7).unwrap();
        assert_eq!(store.metadata("layer-key").unwrap(), Some("layer-value".into()));
    }
}
