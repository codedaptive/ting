// codechi:test zit
//! `Store::schema_version`: the version under the store's kit id.

mod integration {
    use crate::database::test_store::writer;
    use crate::schema::STORE_SCHEMA_VERSION;

    #[test]
    fn zit_is_the_current_version_after_open() {
        let (_dir, store) = writer("schema-version");
        assert_eq!(
            store.schema_version().expect("version"),
            STORE_SCHEMA_VERSION
        );
    }
}
