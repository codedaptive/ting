// codechi:test zit
mod integration {
    use crate::database::segment_vocab::test_vocab::{expected, rows, sample_nodes};
    use crate::database::test_store::writer;
    use crate::database::{Store, StoreBatch, StoreError};

    #[test]
    fn zit_segment_vocab_clear_and_reader_refusal() {
        let (_dir, store) = writer("segment-clear");
        store.write_batch(&StoreBatch { nodes: &sample_nodes(), ..StoreBatch::default() }).unwrap();
        assert_eq!(rows(store.path()), expected());
        store.clear_name_segment_vocab().unwrap();
        assert!(rows(store.path()).is_empty());
        let reader = Store::open_reader(store.path()).unwrap();
        assert!(matches!(reader.clear_name_segment_vocab(), Err(StoreError::ReadOnly)));
    }
}
