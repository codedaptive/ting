// codechi:test zit
mod integration {
    use crate::database::Store;
    use crate::test_dir::TestDir;
    use rusqlite::{Connection, Error, ErrorCode};

    #[test]
    fn zit_overlay_reference_key_rejects_duplicate() {
        let dir = TestDir::new("overlay-reference-key");
        let path = dir.join("index.db");
        let _store = Store::open_writer(&path).unwrap();
        let raw = Connection::open(&path).unwrap();
        let insert = "INSERT INTO reference_overrides (from_node_id,reference_name,reference_kind,line,col) VALUES ('a','name','calls',1,?1)";
        raw.execute(insert, [2]).unwrap();
        assert!(matches!(raw.execute(insert, [2]), Err(Error::SqliteFailure(e, _)) if e.code == ErrorCode::ConstraintViolation));
        raw.execute(insert, [3]).unwrap();
        let count: i64 = raw.query_row("SELECT count(*) FROM reference_overrides", [], |r| r.get(0)).unwrap();
        assert_eq!(count, 2);
    }

    #[test]
    fn zit_overlay_reference_columns_and_primary_key_match_contract() {
        let dir = TestDir::new("overlay-reference-columns");
        let path = dir.join("index.db");
        let _store = Store::open_writer(&path).unwrap();
        let raw = Connection::open(&path).unwrap();
        let mut query = raw.prepare("PRAGMA table_info(reference_overrides)").unwrap();
        let columns = query.query_map([], |r| Ok((r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, i64>(3)?, r.get::<_, i64>(5)?))).unwrap().collect::<Result<Vec<_>, _>>().unwrap();
        assert_eq!(columns, [("from_node_id".into(), "TEXT".into(), 1, 1), ("reference_name".into(), "TEXT".into(), 1, 2), ("reference_kind".into(), "TEXT".into(), 1, 3), ("line".into(), "INTEGER".into(), 1, 4), ("col".into(), "INTEGER".into(), 1, 5)]);
    }
}
