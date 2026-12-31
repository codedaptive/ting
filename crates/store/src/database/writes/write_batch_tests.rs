// codechi:test zit
//! `Store::write_batch`: everything lands in one transaction, with the fork's replace and ignore rules.

mod integration {
    use ::shared::EdgeKind;
    use crate::database::test_store::edge;
    use crate::database::test_store::file;
    use crate::database::test_store::node;
    use crate::database::test_store::reference;
    use crate::database::test_store::seeded;
    use crate::database::test_store::writer;
    use crate::database::BatchReport;
    use crate::database::StoreBatch;

    #[test]
    fn zit_bm25_batch_records_repeated_length_and_distinct_terms() {
        let (_dir, store) = writer("bm25-batch-counts");
        store.fill_search_counts().unwrap();
        let mut item = node("id", "Alpha", "a.ts", 1);
        item.qualified_name = "alpha::Alpine".into();
        item.docstring = Some("alpha alpha".into());
        let nodes = [item];
        store.write_batch(&StoreBatch { nodes: &nodes, ..StoreBatch::default() }).unwrap();
        let raw = rusqlite::Connection::open(store.path()).unwrap();
        let length: i64 = raw.query_row("SELECT length FROM search_lengths WHERE node_id='id'", [], |r| r.get(0)).unwrap();
        // id, alpha, alpha, alpine, alpha, alpha: six occurrences.
        assert_eq!(length, 6);
        let mut query = raw.prepare("SELECT term FROM search_terms WHERE node_id='id' ORDER BY term").unwrap();
        let terms = query.query_map([], |r| r.get::<_, String>(0)).unwrap().collect::<Result<Vec<_>, _>>().unwrap();
        // The four alpha occurrences contribute one distinct term.
        assert_eq!(terms, ["alpha", "alpine", "id"]);
    }

    #[test]
    fn zit_bm25_upsert_replaces_old_terms_and_file() {
        let (_dir, store) = writer("bm25-upsert");
        store.fill_search_counts().unwrap();
        let mut old = node("id", "Old", "old.ts", 1);
        old.qualified_name = "Old".into();
        old.docstring = Some("obsolete".into());
        store.write_batch(&StoreBatch { nodes: &[old], ..StoreBatch::default() }).unwrap();
        let mut new = node("id", "New", "new.ts", 1);
        new.qualified_name = "New".into();
        new.docstring = Some("current".into());
        store.write_batch(&StoreBatch { nodes: &[new], ..StoreBatch::default() }).unwrap();
        let raw = rusqlite::Connection::open(store.path()).unwrap();
        let row: (String, i64) = raw.query_row("SELECT file_path, length FROM search_lengths WHERE node_id='id'", [], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
        // id, new, new, current: four occurrences.
        assert_eq!(row, ("new.ts".into(), 4));
        let mut query = raw.prepare("SELECT term, file_path FROM search_terms WHERE node_id='id' ORDER BY term").unwrap();
        let terms = query.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))).unwrap().collect::<Result<Vec<_>, _>>().unwrap();
        assert_eq!(terms, [("current".into(), "new.ts".into()), ("id".into(), "new.ts".into()), ("new".into(), "new.ts".into())]);
    }

    #[test]
    fn zit_writes_every_part_and_reports_it() {
        let (_dir, store) = writer("batch-all");
        let nodes = [node("n", "n", "n.ts", 1)];
        let edges = [edge("n", "n", EdgeKind::Calls, None)];
        let references = [reference("n", "x", "n.ts")];
        let files = [file("n.ts", "h")];
        let batch = StoreBatch {
            nodes: &nodes,
            edges: &edges,
            references: &references,
            files: &files,
        };
        let report = store.write_batch(&batch).expect("write");
        let expected = BatchReport {
            nodes: 1,
            edges: 1,
            references: 1,
            files: 1,
            ..BatchReport::default()
        };
        assert_eq!(report, expected);
    }

    #[test]
    fn zit_a_stored_node_id_is_replaced_and_the_last_of_a_batch_wins() {
        let (_dir, store) = seeded("batch-replace");
        let nodes = [
            node("a1", "first", "a.ts", 1),
            node("a1", "renamed", "a.ts", 1),
        ];
        let report = store
            .write_batch(&StoreBatch {
                nodes: &nodes,
                ..StoreBatch::default()
            })
            .expect("write");
        assert_eq!((report.nodes, report.nodes_skipped), (1, 1));
        assert_eq!(
            store.node_by_id("a1").expect("read").map(|n| n.name),
            Some("renamed".into())
        );
        assert_eq!(store.counts().expect("counts").nodes, 3);
    }

    #[test]
    fn zit_nodes_without_id_name_or_file_are_skipped() {
        let (_dir, store) = writer("batch-skip");
        let nodes = [
            node("", "x", "x.ts", 1),
            node("y", "", "x.ts", 1),
            node("z", "z", "", 1),
        ];
        let report = store
            .write_batch(&StoreBatch {
                nodes: &nodes,
                ..StoreBatch::default()
            })
            .expect("write");
        assert_eq!((report.nodes, report.nodes_skipped), (0, 3));
    }

    #[test]
    fn zit_a_stored_edge_is_kept_even_without_coordinates() {
        let (_dir, store) = seeded("batch-dup-edge");
        // `b1 -> a2` (calls, no line) is seeded; the same edge again, and a new one at another line.
        let edges = [
            edge("b1", "a2", EdgeKind::Calls, None),
            edge("b1", "a2", EdgeKind::Calls, Some(9)),
        ];
        let report = store
            .write_batch(&StoreBatch {
                edges: &edges,
                ..StoreBatch::default()
            })
            .expect("write");
        assert_eq!((report.edges, report.duplicate_edges), (1, 1));
        assert_eq!(store.counts().expect("counts").edges, 5);
    }

    #[test]
    fn zit_a_file_record_replaces_the_stored_one() {
        let (_dir, store) = seeded("batch-file");
        let files = [file("a.ts", "new-hash")];
        store
            .write_batch(&StoreBatch {
                files: &files,
                ..StoreBatch::default()
            })
            .expect("write");
        assert_eq!(
            store
                .file_by_path("a.ts")
                .expect("read")
                .map(|f| f.content_hash),
            Some("new-hash".into())
        );
    }
}
