// codechi:test zit
mod integration {
    use crate::database::test_store::{node, writer};
    use crate::{SegmentVocabReads, StoreBatch};

    #[test]
    fn zit_segment_vocab_store_trait_matches_inherent_read() {
        let (_dir, store) = writer("segment-trait-store");
        store.write_batch(&StoreBatch {
            nodes: &[node("a", "userId", "a.ts", 1)], ..Default::default()
        }).unwrap();
        let expected = vec![("id".to_string(), "userId".to_string()), ("user".to_string(), "userId".to_string())];
        assert_eq!(SegmentVocabReads::name_segment_vocab_after(&store, None, 10).unwrap(), expected);
        assert_eq!(store.name_segment_vocab_after(None, 10).unwrap(), expected);
    }
}
