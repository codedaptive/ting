// codechi:test zit
//! `Store::open_writer`: creates the file and folder, records the version, reopens, and builds no BM25 counts.

mod integration {
    use crate::database::test_store::writer;
    use crate::database::Store;
    use crate::schema::STORE_SCHEMA_VERSION;

    #[test]
    fn zit_creates_the_file_and_its_folder_and_records_the_version() {
        let (dir, store) = writer("writer-create");
        assert!(dir.join(".ccting/ccting.db").is_file());
        assert_eq!(
            store.schema_version().expect("version"),
            STORE_SCHEMA_VERSION
        );
    }

    #[test]
    fn zit_bm25_open_without_pending_preserves_both_revisions() {
        let (_dir, store) = writer("bm25-open-no-pending");
        store.fill_search_counts().unwrap();
        let nodes = [crate::database::test_store::node("id", "name", "a.ts", 1)];
        store.write_batch(&crate::database::StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
        let before = (store.revision().unwrap(), store.content_revision().unwrap());
        let path = store.path().to_path_buf();
        drop(store);
        let reopened = Store::open_writer(&path).unwrap();
        assert_eq!((reopened.revision().unwrap(), reopened.content_revision().unwrap()), before);
        assert_eq!(reopened.metadata("search_counts_pending").unwrap(), None);
    }

    #[test]
    fn zit_reopens_an_existing_store() {
        let (dir, store) = writer("writer-reopen");
        store.close().expect("close");
        let again = Store::open_writer(&dir.join(".ccting/ccting.db")).expect("reopen");
        assert_eq!(
            again.schema_version().expect("version"),
            STORE_SCHEMA_VERSION
        );
    }
}
