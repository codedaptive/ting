// codechi:test zit
mod integration {
    use crate::database::Store;
    use crate::test_dir::TestDir;
    use rusqlite::{Connection, Error, ErrorCode};

    #[test]
    fn zit_overlay_tombstone_key_rejects_duplicate_path() {
        let dir = TestDir::new("overlay-tombstone-key");
        let path = dir.join("index.db");
        let _store = Store::open_writer(&path).unwrap();
        let raw = Connection::open(&path).unwrap();
        let insert = "INSERT INTO path_tombstones (path) VALUES (?1)";
        raw.execute(insert, ["a.ts"]).unwrap();
        assert!(matches!(raw.execute(insert, ["a.ts"]), Err(Error::SqliteFailure(e, _)) if e.code == ErrorCode::ConstraintViolation));
        raw.execute(insert, ["b.ts"]).unwrap();
        let count: i64 = raw.query_row("SELECT count(*) FROM path_tombstones", [], |r| r.get(0)).unwrap();
        assert_eq!(count, 2);
    }

    #[test]
    fn zit_overlay_tombstone_column_and_primary_key_match_contract() {
        let dir = TestDir::new("overlay-tombstone-columns");
        let path = dir.join("index.db");
        let _store = Store::open_writer(&path).unwrap();
        let raw = Connection::open(&path).unwrap();
        let mut query = raw.prepare("PRAGMA table_info(path_tombstones)").unwrap();
        let columns = query.query_map([], |r| Ok((r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, i64>(3)?, r.get::<_, i64>(5)?))).unwrap().collect::<Result<Vec<_>, _>>().unwrap();
        assert_eq!(columns, [("path".into(), "TEXT".into(), 1, 1)]);
    }
}
