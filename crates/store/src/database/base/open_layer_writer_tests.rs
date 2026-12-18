// codechi:test zit
//! `Store::open_layer_writer`: an overlay open needs an overlay, a refused file is left unwritten, and a new index's
//! BM25 counts are flagged pending while an existing file's flag is left as it is.

mod integration {
    use std::time::Duration;

    use crate::database::search_counts::clear_search_counts_pending::clear_search_counts_pending;
    use crate::database::test_store::{node, seeded, writer};
    use crate::database::{Store, StoreBatch, StoreError};
    use crate::schema::{LAYER_KIND_KEY, LAYER_KIND_OVERLAY};
    use crate::test_dir::TestDir;
    use crate::SearchTotals;

    const WAIT: Duration = Duration::from_millis(10);

    #[test]
    fn zit_reader_refuses_an_older_index_and_writer_replaces_it() {
        use persistence_kit::Storage;

        let mut failures = Vec::new();
        for version in [1, 9, 10] {
            let result = std::panic::catch_unwind(|| {
                let dir = TestDir::new(&format!("schema-old-{version}"));
                let path = dir.join("index.db");
                let kit = crate::database::kit_storage(&path, 1.0).unwrap();
                let mut schema = crate::schema::store_schema();
                schema.version = version;
                schema.tables.iter_mut().find(|table| table.name == "files").unwrap()
                    .columns.retain(|column| column.name != "test_level");
                schema.indices.retain(|index| index.name != "idx_files_declared_tests");
                kit.open(&schema).unwrap();
                drop(kit);
                rusqlite::Connection::open(&path).unwrap().execute(
                    "INSERT INTO files (path,content_hash,language,size,modified_at,indexed_at) VALUES ('tests/a.rs','h','rust',1,1,1)",
                    [],
                ).unwrap();
                assert!(matches!(Store::open_reader(&path), Err(StoreError::SchemaVersion { found, expected: 11 }) if found == version), "version {version}");
                let old = dir.join("original.db");
                std::fs::hard_link(&path, &old).unwrap();
                drop(Store::open_writer(&path).unwrap());
                let store = Store::open_reader(&path).unwrap();
                assert_eq!(store.schema_version().unwrap(), 11, "version {version}");
                assert!(store.file_by_path("tests/a.rs").unwrap().is_none(), "version {version}");
                assert_eq!(store.write_count().unwrap(), 0, "version {version}");
                assert_eq!(store.metadata("search_counts_pending").unwrap().as_deref(), Some("1"), "version {version}");
                assert!(matches!(Store::open_reader(&old), Err(StoreError::SchemaVersion { found, expected: 11 }) if found == version), "version {version}");
            });
            if result.is_err() {
                failures.push(version);
            }
        }
        assert!(failures.is_empty(), "failed versions: {failures:?}");
    }

    #[test]
    fn zit_an_older_overlay_writer_open_is_refused_and_left_unwritten() {
        use persistence_kit::Storage;

        let dir = TestDir::new("old-overlay-writer");
        let path = dir.join("overlay.db");
        let kit = crate::database::kit_storage(&path, 1.0).unwrap();
        let mut schema = crate::schema::store_schema();
        schema.version = 9;
        kit.open(&schema).unwrap();
        rusqlite::Connection::open(&path).unwrap().execute(
            "INSERT INTO project_metadata (key,value,updated_at) VALUES (?1,?2,1)",
            [LAYER_KIND_KEY, LAYER_KIND_OVERLAY],
        ).unwrap();
        drop(kit);
        assert!(matches!(Store::open_layer_writer(&path, WAIT, true), Err(StoreError::SchemaVersion { found: 9, expected: 11 })));
        let kit = crate::database::kit_storage(&path, 1.0).unwrap();
        assert_eq!(kit.current_schema_version_for(crate::schema::STORE_KIT_ID).unwrap(), 9);
    }

    #[test]
    fn zit_an_overlay_open_accepts_a_file_marked_overlay() {
        let (_dir, store) = seeded("layer-writer-overlay");
        let path = store.path().to_path_buf();
        store.set_metadata(LAYER_KIND_KEY, LAYER_KIND_OVERLAY, 1).unwrap();
        drop(store);
        let reopened = Store::open_layer_writer(&path, WAIT, true).unwrap();
        assert_eq!(reopened.counts().unwrap().nodes, 3);
    }

    #[test]
    fn zit_an_overlay_open_refuses_an_index() {
        let (_dir, store) = writer("layer-writer-index");
        let path = store.path().to_path_buf();
        drop(store);
        assert!(matches!(Store::open_layer_writer(&path, WAIT, true),
            Err(StoreError::NotAnOverlay { path: p }) if p == path));
    }

    #[test]
    fn zit_a_refused_new_file_gets_no_store_tables() {
        let dir = TestDir::new("layer-writer-new");
        let path = dir.join("new.db");
        assert!(matches!(Store::open_layer_writer(&path, WAIT, true),
            Err(StoreError::NotAnOverlay { path: p }) if p == path));
        let raw = rusqlite::Connection::open(&path).unwrap();
        let tables: i64 = raw
            .query_row("SELECT count(*) FROM sqlite_master WHERE name = 'project_metadata'", [], |r| r.get(0))
            .unwrap();
        assert_eq!(tables, 0);
    }

    #[test]
    fn zit_new_index_writer_sets_pending_flag() {
        let dir = TestDir::new("open-cold-index");
        let store = Store::open_layer_writer(&dir.join("index.db"), Duration::from_secs(1), false).unwrap();
        assert_eq!(store.metadata("search_counts_pending").unwrap().as_deref(), Some("1"));
    }

    #[test]
    fn zit_existing_ready_index_writer_does_not_set_pending_flag() {
        let (_dir, store) = writer("open-ready-index");
        let path = store.path().to_path_buf();
        rusqlite::Connection::open(&path).unwrap().execute("DELETE FROM project_metadata WHERE key = 'search_counts_pending'", []).unwrap();
        drop(store);
        let store = Store::open_layer_writer(&path, Duration::from_secs(1), false).unwrap();
        assert_eq!(store.metadata("search_counts_pending").unwrap(), None);
    }

    #[test]
    fn zit_reopening_pending_writer_leaves_flag_and_empty_counts() {
        let (_dir, store) = writer("open-pending-index");
        let path = store.path().to_path_buf();
        let nodes = [node("n", "alpha", "a.ts", 1)];
        store.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
        let db = rusqlite::Connection::open(&path).unwrap();
        db.execute_batch("DELETE FROM search_terms; DELETE FROM search_lengths;").unwrap();
        store.set_metadata("search_counts_pending", "1", 0).unwrap();
        drop(store);
        let store = Store::open_layer_writer(&path, Duration::from_secs(1), false).unwrap();
        assert_eq!(store.metadata("search_counts_pending").unwrap().as_deref(), Some("1"));
        let lengths: i64 = db.query_row("SELECT count(*) FROM search_lengths", [], |r| r.get(0)).unwrap();
        let terms: i64 = db.query_row("SELECT count(*) FROM search_terms", [], |r| r.get(0)).unwrap();
        assert_eq!((lengths, terms), (0, 0));
    }

    #[test]
    fn zit_a_new_index_left_without_its_flag_reopens_as_a_built_index_that_counts_batches() {
        let dir = TestDir::new("open-unflagged-new-index");
        let path = dir.join("index.db");
        let store = Store::open_layer_writer(&path, Duration::from_secs(1), false).unwrap();
        clear_search_counts_pending(store.rows().as_ref()).unwrap();
        drop(store);
        let store = Store::open_layer_writer(&path, Duration::from_secs(1), false).unwrap();
        assert_eq!(store.metadata("search_counts_pending").unwrap(), None);
        let nodes = [node("a", "alpha", "x.ts", 1), node("b", "beta", "y.ts", 1)];
        store.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
        // a: a, alpha, x, ts, alpha; b: b, beta, y, ts, beta. Two documents, ten tokens; ts is in both.
        assert_eq!(store.search_totals(&[]).unwrap(), SearchTotals { documents: 2, tokens: 10 });
        let counts = store.term_document_counts(&["alpha", "beta", "ts"], &[]).unwrap();
        assert_eq!((counts["alpha"], counts["beta"], counts["ts"]), (1, 1, 2));
    }
}
