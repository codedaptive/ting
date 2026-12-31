// codechi:test zit
//! Installing the delegate records reads without changing their results.

mod integration {
    use super::super::record_reads::record_reads;
    use crate::database::test_store::node;
    use crate::database::test_store::writer;
    use crate::StoreBatch;

    #[test]
    fn zit_dominant_read_recorder_delegates_and_records() {
        let (_dir, store) = writer("dominant-read-recorder");
        let expected = node("n", "name", "file.ts", 1);
        store
            .write_batch(&StoreBatch {
                nodes: &[expected.clone()],
                ..Default::default()
            })
            .unwrap();
        let reads = record_reads(&store);
        assert_eq!(store.node_by_id("n").unwrap(), Some(expected));
        assert_eq!(
            reads.lock().unwrap().as_slice(),
            &[("nodes".into(), Vec::new())]
        );
    }
}
