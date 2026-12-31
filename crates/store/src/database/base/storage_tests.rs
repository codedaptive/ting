// codechi:test zit
//! `Store::storage`: the storage handle follows the store's connection.

mod integration {
    use std::collections::BTreeMap;

    use persistence_kit::{IsolationLevel, Storage, TypedValue};

    use crate::database::test_store::writer;
    use crate::database::Store;

    fn check_storage_connection(store: &Store, reader: &Store, key: &str, value: &str) {
        let storage = store.storage();
        storage
            .transaction(IsolationLevel::Serializable, &mut |_| {
                storage.row_store().insert(
                    "project_metadata",
                    BTreeMap::from([
                        ("key".into(), TypedValue::Text(key.into())),
                        ("value".into(), TypedValue::Text(value.into())),
                        ("updated_at".into(), TypedValue::Int(1)),
                    ]),
                )?;
                assert_eq!(store.metadata(key).expect("store read"), Some(value.into()));
                assert_eq!(reader.metadata(key).expect("reader read"), None);
                Ok(())
            })
            .expect("commit");
        assert_eq!(reader.metadata(key).expect("committed read"), Some(value.into()));
    }

    #[test]
    fn storage_rows_share_the_stores_connection() {
        let (dir, store) = writer("storage-connection");
        let reader = Store::open_reader(&dir.join(".ccting/ccting.db")).expect("reader");
        check_storage_connection(&store, &reader, "first", "one");
    }

    #[test]
    fn storage_rows_share_the_reconnected_store_connection() {
        let (dir, store) = writer("storage-reconnect");
        let reader = Store::open_reader(&dir.join(".ccting/ccting.db")).expect("reader");
        check_storage_connection(&store, &reader, "before", "one");
        store.reconnect().expect("reconnect");
        check_storage_connection(&store, &reader, "after", "two");
    }
}
