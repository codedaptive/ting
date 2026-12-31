// codechi:test zit

mod integration {
    #[test]
    fn zit_overlay_fresh_store_has_empty_tables() {
        let dir = crate::test_dir::TestDir::new("overlay-fresh-schema");
        let path = dir.join("index.db");
        let _store = crate::database::Store::open_writer(&path).unwrap();
        let raw = rusqlite::Connection::open(&path).unwrap();
        for name in ["path_tombstones", "edge_overrides", "reference_overrides"] {
            let count: i64 = raw.query_row(
                "SELECT count(*) FROM sqlite_master WHERE type='table' AND name=?1", [name], |r| r.get(0),
            ).unwrap();
            assert_eq!(count, 1, "missing {name}");
            let rows: i64 = raw.query_row(&format!("SELECT count(*) FROM {name}"), [], |r| r.get(0)).unwrap();
            assert_eq!(rows, 0, "nonempty {name}");
        }
    }
}
