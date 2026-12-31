// codechi:test zit
//! `Store::replace_file_rows`: the old rows go and the new ones land in one transaction, which moves the revision once.

mod integration {
    use ::shared::EdgeKind;
    use crate::database::test_store::edge;
    use crate::database::test_store::file;
    use crate::database::test_store::node;
    use crate::database::test_store::reference;
    use crate::database::test_store::seeded;
    use crate::database::BatchReport;
    use crate::database::ReplaceReport;
    use crate::database::StoreBatch;

    #[test]
    fn zit_bm25_replace_removes_old_counts_and_keeps_other_files() {
        let (_dir, store) = seeded("bm25-replace");
        store.fill_search_counts().unwrap();
        let nodes = [node("b9", "gamma", "b.ts", 3)];
        store.replace_file_rows(&["b.ts"], &StoreBatch { nodes: &nodes, ..StoreBatch::default() }).unwrap();
        let raw = rusqlite::Connection::open(store.path()).unwrap();
        let mut lengths = raw.prepare("SELECT node_id, length FROM search_lengths ORDER BY node_id").unwrap();
        let rows = lengths.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))).unwrap().collect::<Result<Vec<_>, _>>().unwrap();
        // Each node has id, name, file stem, ts, name: five tokens.
        assert_eq!(rows, [("a1".into(), 5), ("a2".into(), 5), ("b9".into(), 5)]);
        let old: i64 = raw.query_row("SELECT count(*) FROM search_terms WHERE node_id='b1'", [], |r| r.get(0)).unwrap();
        assert_eq!(old, 0);
        // b9, gamma, b, ts are the new node's four distinct terms.
        let new: i64 = raw.query_row("SELECT count(*) FROM search_terms WHERE node_id='b9'", [], |r| r.get(0)).unwrap();
        assert_eq!(new, 4);
    }

    #[test]
    fn zit_deletes_the_old_rows_and_writes_the_new_ones() {
        let (_dir, store) = seeded("replace-one");
        let nodes = [node("b9", "gamma", "b.ts", 3)];
        let edges = [edge("a1", "b9", EdgeKind::Calls, Some(2))];
        let references = [reference("b9", "delta", "b.ts")];
        let files = [file("b.ts", "hb2")];
        let batch = StoreBatch {
            nodes: &nodes,
            edges: &edges,
            references: &references,
            files: &files,
        };
        let report = store.replace_file_rows(&["b.ts"], &batch).expect("replace");
        let written = BatchReport {
            nodes: 1,
            edges: 1,
            references: 1,
            files: 1,
            ..BatchReport::default()
        };
        assert_eq!(
            report,
            ReplaceReport {
                deleted_nodes: 1,
                written
            }
        );
        assert!(store.node_by_id("b1").expect("read").is_none());
        assert_eq!(
            store
                .file_by_path("b.ts")
                .expect("read")
                .map(|f| f.content_hash),
            Some("hb2".into())
        );
        let counts = store.counts().expect("counts");
        // a2 -> a1 stays, a1 -> b9 is new; the three edges touching b1 went with it.
        assert_eq!((counts.nodes, counts.edges, counts.files), (3, 2, 2));
        assert_eq!(counts.pending_references, 2);
    }

    #[test]
    fn zit_replaces_several_files_in_one_batch() {
        let (_dir, store) = seeded("replace-several");
        let nodes = [
            node("a7", "alpha", "a.ts", 1),
            node("b7", "alpha", "b.ts", 1),
        ];
        let files = [file("a.ts", "ha2"), file("b.ts", "hb2")];
        let batch = StoreBatch {
            nodes: &nodes,
            files: &files,
            ..StoreBatch::default()
        };
        let report = store
            .replace_file_rows(&["a.ts", "b.ts"], &batch)
            .expect("replace");
        assert_eq!((report.deleted_nodes, report.written.nodes), (3, 2));
        let counts = store.counts().expect("counts");
        assert_eq!(
            (counts.nodes, counts.edges, counts.pending_references),
            (2, 0, 0)
        );
    }

    #[test]
    fn zit_moves_the_revision_once() {
        let (_dir, store) = seeded("replace-revision");
        let before = store.revision().expect("revision");
        let files = [file("b.ts", "hb2")];
        let batch = StoreBatch {
            files: &files,
            ..StoreBatch::default()
        };
        store.replace_file_rows(&["b.ts"], &batch).expect("replace");
        assert_eq!(store.revision().expect("revision"), before + 1);
    }

    /// A raw connection adds a table whose foreign key to `nodes(id)` is checked at once, and a row pinning node `id`:
    /// deleting that node then fails at its `DELETE`, inside the transaction.
    fn pin_node(db: &std::path::Path, id: &str) {
        let raw = rusqlite::Connection::open(db).expect("a raw connection");
        raw.execute_batch("CREATE TABLE pin (node TEXT REFERENCES nodes(id))")
            .expect("create the pin table");
        raw.execute("INSERT INTO pin (node) VALUES (?1)", [id])
            .expect("pin the node");
    }

    #[test]
    fn zit_a_failed_delete_keeps_the_old_rows_and_writes_none_of_the_new() {
        let (dir, store) = seeded("replace-rollback");
        let before = store.revision().expect("revision");
        pin_node(&dir.join(".ccting/ccting.db"), "b1");
        let nodes = [node("b9", "gamma", "b.ts", 3)];
        let files = [file("b.ts", "hb2")];
        let batch = StoreBatch {
            nodes: &nodes,
            files: &files,
            ..StoreBatch::default()
        };
        store
            .replace_file_rows(&["b.ts"], &batch)
            .expect_err("the pinned node cannot go");
        assert!(store.node_by_id("b1").expect("read").is_some());
        assert!(store.node_by_id("b9").expect("read").is_none());
        assert_eq!(
            store
                .file_by_path("b.ts")
                .expect("read")
                .map(|f| f.content_hash),
            Some("hb".into())
        );
        assert_eq!(store.counts().expect("counts").edges, 4);
        assert_eq!(store.revision().expect("revision"), before);
    }

    #[test]
    fn zit_a_reader_is_refused() {
        let (dir, store) = seeded("replace-reader");
        drop(store);
        let reader = crate::database::Store::open_reader(&dir.join(".ccting/ccting.db"))
            .expect("reader");
        let err = reader
            .replace_file_rows(&["b.ts"], &StoreBatch::default())
            .expect_err("refused");
        assert!(matches!(err, crate::database::StoreError::ReadOnly));
    }
}
