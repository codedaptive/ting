// codechi:test zit
mod integration {
    use crate::database::Store;
    use crate::row::ABSENT_COORDINATE;
    use crate::test_dir::TestDir;
    use rusqlite::{Connection, Error, ErrorCode};

    #[test]
    fn zit_overlay_edge_key_rejects_duplicate_but_accepts_distinct_column() {
        let dir = TestDir::new("overlay-edge-key");
        let path = dir.join("index.db");
        let _store = Store::open_writer(&path).unwrap();
        let raw = Connection::open(&path).unwrap();
        let insert = "INSERT INTO edge_overrides (source,target,kind,line,col) VALUES ('a','b','calls',7,?1)";
        raw.execute(insert, [3]).unwrap();
        assert!(matches!(raw.execute(insert, [3]), Err(Error::SqliteFailure(e, _)) if e.code == ErrorCode::ConstraintViolation));
        raw.execute(insert, [4]).unwrap();
        let count: i64 = raw.query_row("SELECT count(*) FROM edge_overrides", [], |r| r.get(0)).unwrap();
        assert_eq!(count, 2);
    }

    #[test]
    fn zit_overlay_edge_coordinates_default_to_absent() {
        let dir = TestDir::new("overlay-edge-default");
        let path = dir.join("index.db");
        let _store = Store::open_writer(&path).unwrap();
        let raw = Connection::open(&path).unwrap();
        raw.execute("INSERT INTO edge_overrides (source,target,kind) VALUES ('a','b','calls')", []).unwrap();
        let coordinates: (i64, i64) = raw.query_row("SELECT line,col FROM edge_overrides", [], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
        assert_eq!(ABSENT_COORDINATE, -1);
        assert_eq!(coordinates, (-1, -1));
        let synthesized: i64 = raw.query_row("SELECT synthesized FROM edge_overrides", [], |r| r.get(0)).unwrap();
        assert_eq!(synthesized, 0);
    }

    #[test]
    fn zit_overlay_edge_columns_and_primary_key_match_contract() {
        let dir = TestDir::new("overlay-edge-columns");
        let path = dir.join("index.db");
        let _store = Store::open_writer(&path).unwrap();
        let raw = Connection::open(&path).unwrap();
        let mut query = raw.prepare("PRAGMA table_info(edge_overrides)").unwrap();
        let columns = query.query_map([], |r| Ok((r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, i64>(3)?, r.get::<_, i64>(5)?))).unwrap().collect::<Result<Vec<_>, _>>().unwrap();
        assert_eq!(columns, [("source".into(), "TEXT".into(), 1, 1), ("target".into(), "TEXT".into(), 1, 2), ("kind".into(), "TEXT".into(), 1, 3), ("line".into(), "INTEGER".into(), 1, 4), ("col".into(), "INTEGER".into(), 1, 5), ("synthesized".into(), "INTEGER".into(), 1, 0)]);
    }
}
