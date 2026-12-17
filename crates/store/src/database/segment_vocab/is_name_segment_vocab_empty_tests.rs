// codechi:test zit
mod integration {
    use crate::database::test_store::{node, writer};
    use crate::database::{Store, StoreBatch};
    use rusqlite::Connection;

    #[test]
    fn zit_segment_vocab_empty_reader_writer_and_missing_table() {
        let (_dir, store) = writer("segment-empty");
        assert!(store.is_name_segment_vocab_empty().unwrap());
        store.write_batch(&StoreBatch { nodes: &[node("n", "userId", "a.ts", 1)], ..StoreBatch::default() }).unwrap();
        assert!(!store.is_name_segment_vocab_empty().unwrap());
        let path = store.path().to_path_buf();
        drop(store);
        let reader = Store::open_reader(&path).unwrap();
        assert!(!reader.is_name_segment_vocab_empty().unwrap());
        drop(reader);
        Connection::open(&path).unwrap().execute("DROP TABLE name_segment_vocab", []).unwrap();
        let reader = Store::open_reader(&path).unwrap();
        assert!(reader.is_name_segment_vocab_empty().unwrap());
    }
}
