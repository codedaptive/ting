// codechi:test zit
mod integration {
    use crate::database::test_store::{node, writer};
    use crate::{Store, StoreBatch};
    use rusqlite::Connection;

    fn pairs(rows: &[(&str, &str)]) -> Vec<(String, String)> {
        rows.iter().map(|(s, n)| (s.to_string(), n.to_string())).collect()
    }

    #[test]
    fn zit_segment_vocab_full_order_and_limit() {
        let (_dir, store) = writer("segment-read-order");
        let nodes = [node("a", "OrderStateMachine", "a.ts", 1), node("b", "orderId", "b.ts", 1)];
        store.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
        assert_eq!(store.name_segment_vocab_after(None, 20).unwrap(), pairs(&[
            ("id", "orderId"), ("machine", "OrderStateMachine"), ("order", "OrderStateMachine"),
            ("order", "orderId"), ("state", "OrderStateMachine"),
        ]));
        assert_eq!(store.name_segment_vocab_after(None, 2).unwrap(), pairs(&[
            ("id", "orderId"), ("machine", "OrderStateMachine"),
        ]));
        assert!(store.name_segment_vocab_after(None, 0).unwrap().is_empty());
    }

    #[test]
    fn zit_segment_vocab_pages_across_equal_segments() {
        let (_dir, store) = writer("segment-read-pages");
        let nodes = [node("a", "OrderStateMachine", "a.ts", 1), node("b", "orderId", "b.ts", 1)];
        store.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
        assert_eq!(store.name_segment_vocab_after(None, 2).unwrap(), pairs(&[("id", "orderId"), ("machine", "OrderStateMachine")]));
        assert_eq!(store.name_segment_vocab_after(Some(("machine", "OrderStateMachine")), 1).unwrap(), pairs(&[("order", "OrderStateMachine")]));
        assert_eq!(store.name_segment_vocab_after(Some(("order", "OrderStateMachine")), 2).unwrap(), pairs(&[("order", "orderId"), ("state", "OrderStateMachine")]));
        assert!(store.name_segment_vocab_after(Some(("state", "OrderStateMachine")), 1).unwrap().is_empty());
    }

    #[test]
    fn zit_segment_vocab_reader_returns_stale_rows() {
        let (_dir, store) = writer("segment-read-stale");
        Connection::open(store.path()).unwrap().execute(
            "INSERT INTO name_segment_vocab (segment, name) VALUES ('orphan', 'OrphanName')", [],
        ).unwrap();
        let reader = Store::open_reader(store.path()).unwrap();
        assert_eq!(reader.name_segment_vocab_after(None, 10).unwrap(), pairs(&[("orphan", "OrphanName")]));
    }

    #[test]
    fn zit_segment_vocab_missing_table_reader_is_empty() {
        let (_dir, store) = writer("segment-read-missing");
        let path = store.path().to_path_buf();
        drop(store);
        Connection::open(&path).unwrap().execute("DROP TABLE name_segment_vocab", []).unwrap();
        let reader = Store::open_reader(&path).unwrap();
        assert!(reader.name_segment_vocab_after(None, 10).unwrap().is_empty());
    }
}
