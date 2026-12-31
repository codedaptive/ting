// codechi:test zit
mod integration {
    use crate::database::test_store::{node, writer};
    use crate::{Store, StoreBatch, StoreError};

    /// Every `search_lengths` row as (node_id, file_path, length), sorted.
    fn length_rows(db: &rusqlite::Connection) -> Vec<(String, String, i64)> {
        let mut query = db.prepare("SELECT node_id, file_path, length FROM search_lengths ORDER BY node_id").unwrap();
        query.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap().collect::<Result<_, _>>().unwrap()
    }

    /// Every `search_terms` row as (node_id, term, file_path), sorted.
    fn term_rows(db: &rusqlite::Connection) -> Vec<(String, String, String)> {
        let mut query = db.prepare("SELECT node_id, term, file_path FROM search_terms ORDER BY node_id, term").unwrap();
        query.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap().collect::<Result<_, _>>().unwrap()
    }

    /// The rows `node("a", "alpha", "x.ts", 1)` and `node("b", "beta", "y.ts", 1)` must leave, worked out by hand: each
    /// node's tokens are its id, its name and its qualified name `<file>::<name>` (a: a, alpha, x, ts, alpha), so 5
    /// tokens and 4 distinct terms each.
    fn expected_lengths() -> Vec<(String, String, i64)> {
        vec![("a".into(), "x.ts".into(), 5), ("b".into(), "y.ts".into(), 5)]
    }

    fn expected_terms() -> Vec<(String, String, String)> {
        [("a", "a", "x.ts"), ("a", "alpha", "x.ts"), ("a", "ts", "x.ts"), ("a", "x", "x.ts")]
            .into_iter()
            .chain([("b", "b", "y.ts"), ("b", "beta", "y.ts"), ("b", "ts", "y.ts"), ("b", "y", "y.ts")])
            .map(|(id, term, file)| (id.into(), term.into(), file.into()))
            .collect()
    }

    #[test]
    fn zit_fill_search_counts_rebuilds_all_nodes_and_clears_pending() {
        let (_dir, store) = writer("fill-search-counts");
        let nodes = [node("a", "alpha", "x.ts", 1), node("b", "beta", "y.ts", 1)];
        store.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
        let db = rusqlite::Connection::open(store.path()).unwrap();
        db.execute_batch("DELETE FROM search_terms; DELETE FROM search_lengths; INSERT INTO search_lengths (node_id, file_path, length) VALUES ('ghost', 'g.ts', 7);").unwrap();
        store.set_metadata("search_counts_pending", "1", 0).unwrap();
        store.fill_search_counts().unwrap();
        assert_eq!(length_rows(&db), expected_lengths());
        assert_eq!(term_rows(&db), expected_terms());
        assert_eq!(store.metadata("search_counts_pending").unwrap(), None);
    }

    #[test]
    fn zit_fill_search_counts_reader_refuses_without_changing_rows_or_flag() {
        let (_dir, writer) = writer("fill-search-reader");
        let nodes = [node("a", "alpha", "x.ts", 1)];
        writer.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
        let db = rusqlite::Connection::open(writer.path()).unwrap();
        db.execute_batch("DELETE FROM search_terms; DELETE FROM search_lengths;").unwrap();
        writer.set_metadata("search_counts_pending", "1", 0).unwrap();
        let reader = Store::open_reader(writer.path()).unwrap();
        assert!(matches!(reader.fill_search_counts(), Err(StoreError::ReadOnly)));
        assert_eq!(reader.metadata("search_counts_pending").unwrap().as_deref(), Some("1"));
        let lengths: i64 = db.query_row("SELECT count(*) FROM search_lengths", [], |r| r.get(0)).unwrap();
        let terms: i64 = db.query_row("SELECT count(*) FROM search_terms", [], |r| r.get(0)).unwrap();
        assert_eq!((lengths, terms), (0, 0));
    }

    #[test]
    fn zit_fill_search_counts_failure_rolls_back_counts() {
        let (_dir, store) = writer("fill-search-rollback");
        let nodes = [node("a", "alpha", "x.ts", 1)];
        store.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
        let db = rusqlite::Connection::open(store.path()).unwrap();
        db.execute_batch("DELETE FROM search_terms; DELETE FROM search_lengths; CREATE TRIGGER refuse_count BEFORE INSERT ON search_terms BEGIN SELECT RAISE(ABORT, 'refused'); END;").unwrap();
        store.set_metadata("search_counts_pending", "1", 0).unwrap();
        assert!(store.fill_search_counts().is_err());
        let lengths: i64 = db.query_row("SELECT count(*) FROM search_lengths", [], |r| r.get(0)).unwrap();
        let terms: i64 = db.query_row("SELECT count(*) FROM search_terms", [], |r| r.get(0)).unwrap();
        assert_eq!((lengths, terms), (0, 0));
    }

    #[test]
    fn zit_fill_search_counts_failure_at_the_clear_rolls_back_counts() {
        let (_dir, store) = writer("fill-search-clear-refused");
        let nodes = [node("a", "alpha", "x.ts", 1)];
        store.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
        store.set_metadata("search_counts_pending", "1", 0).unwrap();
        let db = rusqlite::Connection::open(store.path()).unwrap();
        db.execute_batch("CREATE TRIGGER refuse_clear BEFORE DELETE ON project_metadata WHEN OLD.key = 'search_counts_pending' BEGIN SELECT RAISE(ABORT, 'refused'); END;").unwrap();
        assert!(store.fill_search_counts().is_err());
        let lengths: i64 = db.query_row("SELECT count(*) FROM search_lengths", [], |r| r.get(0)).unwrap();
        let terms: i64 = db.query_row("SELECT count(*) FROM search_terms", [], |r| r.get(0)).unwrap();
        assert_eq!((lengths, terms), (0, 0));
    }

    #[test]
    fn zit_fill_search_counts_replaces_stale_lengths() {
        let (_dir, store) = writer("fill-stale-counts");
        store.fill_search_counts().unwrap();
        let nodes = [node("a", "alpha", "x.ts", 1), node("b", "beta", "y.ts", 1)];
        store.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
        let raw = rusqlite::Connection::open(store.path()).unwrap();
        raw.execute_batch("DELETE FROM search_terms; UPDATE search_lengths SET length = 99 WHERE node_id = 'a'; INSERT INTO search_lengths (node_id, file_path, length) VALUES ('ghost', 'g.ts', 7);").unwrap();
        store.set_metadata("search_counts_pending", "1", 0).unwrap();
        store.fill_search_counts().unwrap();
        // The ghost row and a's stale length are gone.
        assert_eq!(length_rows(&raw), expected_lengths());
        assert_eq!(term_rows(&raw), expected_terms());
        assert_eq!(store.metadata("search_counts_pending").unwrap(), None);
    }

    #[test]
    fn zit_fill_search_counts_moves_revision_but_not_content_revision() {
        for case in ["fill_search_counts", "write_batch nodes", "delete_file_rows"] {
            let (_dir, store) = writer("fill-search-content-revision");
            let nodes = [node("a", "alpha", "x.ts", 1), node("b", "beta", "y.ts", 1)];
            store.finish_index_job(&StoreBatch { nodes: &nodes, ..Default::default() }, &[], 1).unwrap();
            store.fill_search_counts().unwrap();
            let before = (store.revision().unwrap(), store.content_revision().unwrap());
            match case {
                "fill_search_counts" => store.fill_search_counts().unwrap(),
                "write_batch nodes" => {
                    store.write_batch(&StoreBatch { nodes: &[node("c", "gamma", "z.ts", 1)], ..Default::default() }).unwrap();
                }
                "delete_file_rows" => {
                    store.delete_file_rows("x.ts").unwrap();
                }
                _ => unreachable!(),
            }
            let after = (store.revision().unwrap(), store.content_revision().unwrap());
            assert_ne!(after.0, before.0, "{case}: revision moves");
            if case == "fill_search_counts" {
                assert_eq!(after.1, before.1, "{case}: content revision stays");
            } else {
                assert_ne!(after.1, before.1, "{case}: content revision moves");
            }
        }
    }
}
