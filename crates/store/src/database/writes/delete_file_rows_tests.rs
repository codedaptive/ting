// codechi:test zit
//! `Store::delete_file_rows`: the file, its nodes, their edges both ways and their references go; others stay.

mod integration {
    use crate::database::test_store::seeded;

    #[test]
    fn zit_bm25_delete_removes_only_that_files_counts() {
        let (_dir, store) = seeded("bm25-delete");
        store.fill_search_counts().unwrap();
        store.delete_file_rows("b.ts").unwrap();
        let raw = rusqlite::Connection::open(store.path()).unwrap();
        let mut lengths = raw.prepare("SELECT node_id, length FROM search_lengths ORDER BY node_id").unwrap();
        let rows = lengths.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))).unwrap().collect::<Result<Vec<_>, _>>().unwrap();
        // a1 alpha a ts alpha; a2 beta a ts beta: five tokens each.
        assert_eq!(rows, [("a1".into(), 5), ("a2".into(), 5)]);
        let remaining: i64 = raw.query_row("SELECT count(*) FROM search_terms WHERE file_path='b.ts'", [], |r| r.get(0)).unwrap();
        assert_eq!(remaining, 0);
        // Each surviving node has four distinct terms.
        let terms: i64 = raw.query_row("SELECT count(*) FROM search_terms", [], |r| r.get(0)).unwrap();
        assert_eq!(terms, 8);
    }

    #[test]
    fn zit_removes_a_file_and_everything_hanging_off_its_nodes() {
        let (_dir, store) = seeded("delete-file");
        assert_eq!(store.delete_file_rows("b.ts").expect("delete"), 1);
        let counts = store.counts().expect("counts");
        // a1 -> b1, a2 -> b1 and b1 -> a2 touched b1; only a2 -> a1 stays.
        assert_eq!((counts.nodes, counts.edges, counts.files), (2, 1, 1));
        assert!(store.file_by_path("b.ts").expect("read").is_none());
        assert!(store.node_by_id("b1").expect("read").is_none());
    }

    #[test]
    fn zit_removes_the_references_from_its_nodes() {
        let (_dir, store) = seeded("delete-refs");
        store.delete_file_rows("a.ts").expect("delete");
        assert_eq!(store.counts().expect("counts").pending_references, 0);
    }

    #[test]
    fn zit_a_path_with_nothing_stored_deletes_nothing() {
        let (_dir, store) = seeded("delete-none");
        assert_eq!(store.delete_file_rows("missing.ts").expect("delete"), 0);
        assert_eq!(store.counts().expect("counts").nodes, 3);
    }

    #[test]
    fn zit_another_files_references_stay() {
        let (_dir, store) = seeded("delete-keeps-refs");
        // The one pending reference is from a1, in a.ts.
        store.delete_file_rows("b.ts").expect("delete");
        assert_eq!(store.counts().expect("counts").pending_references, 1);
    }
}
