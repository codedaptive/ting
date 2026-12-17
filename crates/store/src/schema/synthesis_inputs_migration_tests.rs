// codechi:test zit
mod integration {
    use persistence_kit::{BackendConfiguration, EstateConfiguration, RowKey, SchemaDeclaration, SqliteStorage, Storage};
    use rusqlite::Connection;

    use super::super::{store_schema, STORE_KIT_ID, STORE_SCHEMA_VERSION};
    use crate::database::Store;
    use crate::test_dir::TestDir;

    fn v1_file(label: &str, populated: bool) -> TestDir {
        let dir = TestDir::new(label);
        let path = dir.join("index.db");
        let kit = SqliteStorage::new(EstateConfiguration::new(
            RowKey::nil(),
            BackendConfiguration::Sqlite { path: path.to_str().unwrap().to_string(), busy_timeout_secs: 1.0 },
        )).unwrap();
        let tables = store_schema().tables.into_iter().filter(|table| table.name != "search_lengths" && table.name != "search_terms").collect();
        kit.open(&SchemaDeclaration::new(STORE_KIT_ID, 1, tables)).unwrap();
        drop(kit);
        if populated {
            let raw = Connection::open(&path).unwrap();
            raw.execute("INSERT INTO files (path, content_hash, language, size, modified_at, indexed_at, node_count, generated) VALUES ('a.ts', 'hash', 'typescript', 10, 1, 2, 1, 0)", []).unwrap();
        }
        dir
    }

    fn v2_file(label: &str, populated: bool) -> TestDir {
        let dir = TestDir::new(label);
        let path = dir.join("index.db");
        let kit = SqliteStorage::new(EstateConfiguration::new(
            RowKey::nil(),
            BackendConfiguration::Sqlite { path: path.to_str().unwrap().to_string(), busy_timeout_secs: 1.0 },
        )).unwrap();
        let tables = store_schema().tables.into_iter().filter(|table| table.name != "search_lengths" && table.name != "search_terms").collect();
        let schema = SchemaDeclaration::new(STORE_KIT_ID, 2, tables)
            .with_migrations(vec![super::super::synthesis_inputs_migration::synthesis_inputs_migration()]);
        kit.open(&schema).unwrap();
        drop(kit);
        if populated {
            Connection::open(&path).unwrap().execute("INSERT INTO nodes (id,kind,name,name_lower,qualified_name,file_path,language,start_line,end_line,start_column,end_column,docstring,updated_at) VALUES ('id','function','Alpha','alpha','alpha::Alpine','a.ts','typescript',1,3,0,1,'alpha alpha',1)", []).unwrap();
        }
        dir
    }

    #[test]
    fn zit_bm25_fresh_is_current_and_pending() {
        let dir = TestDir::new("bm25-fresh");
        let store = Store::open_writer(&dir.join("index.db")).unwrap();
        assert_eq!(store.schema_version().unwrap(), STORE_SCHEMA_VERSION);
        assert_eq!(store.metadata("search_counts_pending").unwrap().as_deref(), Some("1"));
    }

    #[test]
    fn zit_bm25_populated_v2_open_keeps_flag_and_fill_builds_counts() {
        let dir = v2_file("bm25-v2-populated", true);
        let path = dir.join("index.db");
        let store = Store::open_writer(&path).unwrap();
        assert_eq!(store.schema_version().unwrap(), STORE_SCHEMA_VERSION);
        assert_eq!(store.metadata("search_counts_pending").unwrap().as_deref(), Some("1"));
        assert_eq!(store.content_revision().unwrap(), 0);
        let raw = Connection::open(&path).unwrap();
        let lengths: i64 = raw.query_row("SELECT count(*) FROM search_lengths", [], |r| r.get(0)).unwrap();
        assert_eq!(lengths, 0);
        store.fill_search_counts().unwrap();
        assert_eq!(store.metadata("search_counts_pending").unwrap(), None);
        assert!(store.content_revision().unwrap() > 0);
        let length: i64 = raw.query_row("SELECT length FROM search_lengths WHERE node_id='id'", [], |r| r.get(0)).unwrap();
        // id, alpha, alpha, alpine, alpha, alpha: six occurrences.
        assert_eq!(length, 6);
        let mut query = raw.prepare("SELECT term FROM search_terms WHERE node_id='id' ORDER BY term").unwrap();
        let terms = query.query_map([], |r| r.get::<_, String>(0)).unwrap().collect::<Result<Vec<_>, _>>().unwrap();
        assert_eq!(terms, ["alpha", "alpine", "id"]);
    }

    #[test]
    fn zit_bm25_empty_v2_open_does_not_backfill_or_move_revisions() {
        let dir = v2_file("bm25-v2-empty", false);
        let store = Store::open_writer(&dir.join("index.db")).unwrap();
        assert_eq!(store.schema_version().unwrap(), STORE_SCHEMA_VERSION);
        assert_eq!(store.metadata("search_counts_pending").unwrap(), None);
        assert_eq!(store.revision().unwrap(), 0);
        assert_eq!(store.content_revision().unwrap(), 0);
    }

    #[test]
    fn zit_bm25_reader_refuses_v2() {
        let dir = v2_file("bm25-reader-v2", true);
        assert!(matches!(Store::open_reader(&dir.join("index.db")), Err(crate::database::StoreError::SchemaVersion { found: 2, expected: STORE_SCHEMA_VERSION })));
    }

    #[test]
    fn zit_synthesis_inputs_fresh_schema_has_cascading_file_key_and_no_pending_flag() {
        let dir = TestDir::new("synthesis-schema-fresh");
        let path = dir.join("index.db");
        let store = Store::open_writer(&path).unwrap();
        assert_eq!(store.schema_version().unwrap(), STORE_SCHEMA_VERSION);
        assert_eq!(store.metadata("synthesis_pending").unwrap(), None);
        let raw = Connection::open(&path).unwrap();
        let mut columns = raw.prepare("PRAGMA table_info(synthesis_inputs)").unwrap();
        let columns = columns.query_map([], |row| Ok((row.get::<_, String>(1)?, row.get::<_, String>(2)?, row.get::<_, i64>(5)?))).unwrap().collect::<Result<Vec<_>, _>>().unwrap();
        assert_eq!(columns, [("file_path".to_string(), "TEXT".to_string(), 1)]);
        let mut keys = raw.prepare("PRAGMA foreign_key_list(synthesis_inputs)").unwrap();
        let keys = keys.query_map([], |row| Ok((row.get::<_, String>(2)?, row.get::<_, String>(3)?, row.get::<_, String>(4)?, row.get::<_, String>(6)?))).unwrap().collect::<Result<Vec<_>, _>>().unwrap();
        assert_eq!(keys, [("files".to_string(), "file_path".to_string(), "path".to_string(), "CASCADE".to_string())]);
    }

    #[test]
    fn zit_synthesis_inputs_upgrade_of_populated_v1_sets_pending() {
        let dir = v1_file("synthesis-schema-populated", true);
        let path = dir.join("index.db");
        let store = Store::open_writer(&path).unwrap();
        assert_eq!(store.schema_version().unwrap(), STORE_SCHEMA_VERSION);
        assert_eq!(store.metadata("synthesis_pending").unwrap().as_deref(), Some("1"));
        let raw = Connection::open(&path).unwrap();
        let count: i64 = raw.query_row("SELECT count(*) FROM synthesis_inputs", [], |row| row.get(0)).unwrap();
        assert_eq!(count, 0);
    }

    #[test]
    fn zit_synthesis_inputs_upgrade_of_empty_v1_does_not_set_pending() {
        let dir = v1_file("synthesis-schema-empty", false);
        let store = Store::open_writer(&dir.join("index.db")).unwrap();
        assert_eq!(store.schema_version().unwrap(), STORE_SCHEMA_VERSION);
        assert_eq!(store.metadata("synthesis_pending").unwrap(), None);
    }
}
