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

    /// A version-2 file as that release left it: no count tables, and only the migrations up to version 2. It holds a
    /// readable node `good` and, after it, a node `bad` whose `kind` names no node kind, so `node_from_row` refuses it.
    fn v2_file_with_unreadable_node(dir: &crate::test_dir::TestDir) -> std::path::PathBuf {
        use persistence_kit::{BackendConfiguration, EstateConfiguration, RowKey, SqliteStorage, Storage};
        let path = dir.join("index.db");
        let kit = SqliteStorage::new(EstateConfiguration::new(
            RowKey::nil(),
            BackendConfiguration::Sqlite { path: path.to_str().unwrap().to_string(), busy_timeout_secs: 1.0 },
        ))
        .unwrap();
        let mut schema = crate::schema::store_schema();
        schema.version = 2;
        let counts = |table: &str| table == "search_lengths" || table == "search_terms";
        schema.tables.retain(|table| !counts(&table.name));
        schema.indices.retain(|index| !counts(&index.table));
        schema.migrations.retain(|migration| migration.to_version <= 2);
        kit.open(&schema).unwrap();
        drop(kit);
        let insert = "INSERT INTO nodes (id,kind,name,name_lower,qualified_name,file_path,language,start_line,end_line,start_column,end_column,updated_at) VALUES (?1,?2,'Alpha','alpha','alpha','a.ts','typescript',1,3,0,1,1)";
        let raw = rusqlite::Connection::open(&path).unwrap();
        raw.execute(insert, ["good", "function"]).unwrap();
        raw.execute(insert, ["bad", "no_such_kind"]).unwrap();
        path
    }

    #[test]
    fn zit_bm25_open_keeps_a_migrated_flag_and_fill_builds_the_counts() {
        let dir = crate::test_dir::TestDir::new("bm25-open-migrated-flag");
        let path = v2_file_with_unreadable_node(&dir);
        let store = Store::open_writer(&path).unwrap();
        let raw = rusqlite::Connection::open(&path).unwrap();
        let count = |sql: &str| raw.query_row(sql, [], |row| row.get::<_, i64>(0)).unwrap();
        assert_eq!(store.metadata("search_counts_pending").unwrap().as_deref(), Some("1"));
        assert_eq!(count("SELECT count(*) FROM search_lengths"), 0);
        assert_eq!(count("SELECT count(*) FROM search_terms"), 0);
        assert!(matches!(store.fill_search_counts(), Err(crate::database::StoreError::Row(_))));
        assert_eq!(store.metadata("search_counts_pending").unwrap().as_deref(), Some("1"));
        assert_eq!(count("SELECT count(*) FROM search_lengths"), 0);
        raw.execute("UPDATE nodes SET kind='function' WHERE id='bad'", []).unwrap();
        store.fill_search_counts().unwrap();
        assert_eq!(store.metadata("search_counts_pending").unwrap(), None);
        assert_eq!(count("SELECT count(*) FROM search_lengths"), 2);
    }
}
