// codechi:test rit
//! `Store::finish_index_job`: rows, metadata, the count and the cleared mark land together, or none of them.

mod integration {
    use shared::Node;

    use crate::database::test_store::{file, node, writer};
    use crate::{BatchReport, IndexCompletion, Store, StoreBatch, StoreError};

    #[test]
    fn zit_finish_index_job() {
        let (_dir, store) = writer("finish-index-job");
        let raw = rusqlite::Connection::open(store.path()).unwrap();
        raw.execute_batch("CREATE TRIGGER fail_node BEFORE INSERT ON nodes WHEN NEW.id='bad' BEGIN SELECT RAISE(ABORT, 'node'); END;").unwrap();
        let reader = Store::open_reader(store.path()).unwrap();
        let good = [node("n1", "one", "one.ts", 1)];
        let bad = [node("bad", "bad", "bad.ts", 1)];
        let files = [file("one.ts", "h1")];
        // (case, store is the reader, nodes, metadata, Ok(count, nodes written) or Err, count after, completion after)
        let rows: [(&str, bool, &[Node], &[(&str, &str)], Option<(u64, usize)>, u64, IndexCompletion); 4] = [
            ("rows-and-metadata", false, &good, &[("indexed_at_commit", "c1")], Some((1, 1)), 1, IndexCompletion::Complete),
            ("plain", false, &[], &[], Some((2, 0)), 2, IndexCompletion::Complete),
            ("failing-batch", false, &bad, &[("indexed_at_commit", "c3")], None, 2, IndexCompletion::Incomplete),
            ("reader", true, &[], &[], None, 2, IndexCompletion::Incomplete),
        ];
        for (case, on_reader, nodes, metadata, expected, count_after, completion_after) in rows {
            store.begin_index_job(7).unwrap();
            store.mark_copied_in(7).unwrap();
            let batch = StoreBatch { nodes, files: if nodes.is_empty() { &[] } else { &files }, ..Default::default() };
            let target = if on_reader { &reader } else { &store };
            let result = target.finish_index_job(&batch, metadata, 11);
            match expected {
                Some((count, written)) => assert_eq!(
                    result.unwrap(),
                    (BatchReport { nodes: written, files: written, ..Default::default() }, count),
                    "{case}"
                ),
                None if on_reader => assert!(matches!(result, Err(StoreError::ReadOnly)), "{case}"),
                None => assert!(result.is_err(), "{case}"),
            }
            assert_eq!(store.write_count().unwrap(), count_after, "{case}");
            assert_eq!(store.completion().unwrap(), completion_after, "{case}");
            assert_eq!(store.copied_in().unwrap(), expected.is_none(), "{case}");
            assert_eq!(store.metadata("indexed_at_commit").unwrap().as_deref(), Some("c1"), "{case}");
        }
        assert_eq!(store.nodes_by_file("one.ts").unwrap(), [node("n1", "one", "one.ts", 1)]);
        assert!(store.nodes_by_file("bad.ts").unwrap().is_empty());
    }
}
