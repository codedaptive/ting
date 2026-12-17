// codechi:test zit
//! `insert_nodes`: counts and the replace path, below `write_batch`.

mod integration {
    use crate::database::base::in_transaction::in_transaction;
    use crate::database::segment_vocab::test_vocab::{expected, rows, sample_nodes};
    use crate::database::test_store::{node, writer};
    use crate::database::writes::batch_report::BatchReport;
    use crate::database::writes::insert_nodes::insert_nodes;
    use crate::database::{FileWrites, LayeredStore, StoreBatch};

    #[test]
    fn zit_inserting_an_existing_id_replaces_it() {
        let (_dir, store) = writer("insert-nodes");
        let rows = store.rows();
        let rows = rows.as_ref();
        let mut report = BatchReport::default();
        let storage = store.storage();
        in_transaction(
            storage.as_ref(),
            || insert_nodes(rows, &[node("n", "one", "n.ts", 1)], &mut report),
            || {},
        )
        .expect("first");
        in_transaction(
            storage.as_ref(),
            || insert_nodes(rows, &[node("n", "two", "n.ts", 1)], &mut report),
            || {},
        )
        .expect("second");
        assert_eq!(report.nodes, 2);
        assert_eq!(
            store.node_by_id("n").expect("read").map(|n| n.name),
            Some("two".into())
        );
    }

    #[test]
    fn zit_segment_vocab_batch_excludes_files_imports_empty_and_deduplicates() {
        let (_dir, store) = writer("segment-batch");
        let mut nodes = sample_nodes();
        nodes.push(node("duplicate", "userId", "b.ts", 1));
        nodes.push(node("empty", "", "b.ts", 2));
        let batch = StoreBatch { nodes: &nodes, ..StoreBatch::default() };
        store.write_batch(&batch).unwrap();
        store.write_batch(&batch).unwrap();
        assert_eq!(rows(store.path()), expected());
    }

    #[test]
    fn zit_segment_vocab_replace_retains_orphan_and_adds_new_name() {
        let (_dir, store) = writer("segment-replace");
        store.write_batch(&StoreBatch { nodes: &[node("n", "userId", "a.ts", 1)], ..StoreBatch::default() }).unwrap();
        store.replace_file_rows(&["a.ts"], &StoreBatch { nodes: &[node("n2", "OrderStateMachine", "a.ts", 1)], ..StoreBatch::default() }).unwrap();
        assert_eq!(rows(store.path()), expected());
    }

    #[test]
    fn zit_segment_vocab_layered_batch_writes_overlay() {
        let (dir, base) = writer("segment-overlay");
        let path = dir.join("overlay.db");
        let layer = LayeredStore::create(&path, Box::new(base)).unwrap();
        layer.write_batch(&StoreBatch { nodes: &sample_nodes(), ..StoreBatch::default() }).unwrap();
        assert_eq!(rows(&path), expected());
    }

    #[test]
    fn zit_segment_vocab_layered_replace_writes_overlay() {
        let (dir, base) = writer("segment-overlay-replace");
        let path = dir.join("overlay.db");
        let layer = LayeredStore::create(&path, Box::new(base)).unwrap();
        layer.replace_file_rows(&["a.ts"], &StoreBatch { nodes: &sample_nodes(), ..StoreBatch::default() }).unwrap();
        assert_eq!(rows(&path), expected());
    }

    #[test]
    fn zit_insert_nodes_with_pending_flag_does_not_write_counts() {
        let (_dir, store) = writer("insert-nodes-cold");
        store.set_metadata("search_counts_pending", "1", 0).unwrap();
        let rows = store.rows();
        let storage = store.storage();
        let mut report = BatchReport::default();
        in_transaction(storage.as_ref(), || insert_nodes(rows.as_ref(), &[node("n", "alpha", "a.ts", 1)], &mut report), || {}).unwrap();
        let db = rusqlite::Connection::open(store.path()).unwrap();
        let lengths: i64 = db.query_row("SELECT count(*) FROM search_lengths", [], |r| r.get(0)).unwrap();
        let terms: i64 = db.query_row("SELECT count(*) FROM search_terms", [], |r| r.get(0)).unwrap();
        assert_eq!((lengths, terms), (0, 0));
        assert!(store.node_by_id("n").unwrap().is_some());
    }

    #[test]
    fn zit_insert_nodes_ready_replaces_previous_terms() {
        let (_dir, store) = writer("insert-nodes-ready");
        let db = rusqlite::Connection::open(store.path()).unwrap();
        db.execute("DELETE FROM project_metadata WHERE key = 'search_counts_pending'", []).unwrap();
        let rows = store.rows();
        let storage = store.storage();
        let mut report = BatchReport::default();
        in_transaction(storage.as_ref(), || insert_nodes(rows.as_ref(), &[node("n", "alpha", "a.ts", 1)], &mut report), || {}).unwrap();
        in_transaction(storage.as_ref(), || insert_nodes(rows.as_ref(), &[node("n", "beta", "b.ts", 1)], &mut report), || {}).unwrap();
        let counts = store.term_document_counts(&["alpha", "beta"], &[]).unwrap();
        assert_eq!(counts["alpha"], 0);
        assert_eq!(counts["beta"], 1);
        let lengths: i64 = db.query_row("SELECT count(*) FROM search_lengths WHERE node_id = 'n' AND file_path = 'b.ts'", [], |r| r.get(0)).unwrap();
        assert_eq!(lengths, 1);
    }
}
