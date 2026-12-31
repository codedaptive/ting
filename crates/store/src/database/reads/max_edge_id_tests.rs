// codechi:test zit
//! The live maximum edge id, including an empty store and deletions.

mod integration {
    use ::shared::EdgeKind;
    use crate::database::test_store::edge;
    use crate::database::test_store::writer;
    use crate::database::Store;
    use crate::database::StoreBatch;
    use crate::HideCauses;

    #[test]
    fn zit_resurrect_reads_max_edge_id_tracks_live_rows_without_writing() {
        let (dir, store) = writer("max-edge-id");
        assert_eq!(store.max_edge_id().unwrap(), 0);
        let edges = [edge("s", "t", EdgeKind::Calls, Some(1))];
        store
            .write_batch(&StoreBatch {
                edges: &edges,
                ..StoreBatch::default()
            })
            .unwrap();
        let first = store.max_edge_id().unwrap();
        assert!(first > 0);
        // A skipped duplicate may consume an AUTOINCREMENT value, but is not a stored edge.
        store
            .write_batch(&StoreBatch {
                edges: &edges,
                ..StoreBatch::default()
            })
            .unwrap();
        assert_eq!(store.max_edge_id().unwrap(), first);
        let later = [edge("s", "t", EdgeKind::References, Some(2))];
        store
            .write_batch(&StoreBatch {
                edges: &later,
                ..StoreBatch::default()
            })
            .unwrap();
        let last = store.max_edge_id().unwrap();
        assert!(last > first);
        let reader = Store::open_reader(&dir.join(".ccting/ccting.db")).unwrap();
        let revision = store.revision().unwrap();
        assert_eq!(reader.max_edge_id().unwrap(), last);
        assert_eq!(store.revision().unwrap(), revision);
        store.delete_edges_by_id(&[last], &HideCauses::new()).unwrap();
        assert_eq!(reader.max_edge_id().unwrap(), first);
        store.delete_edges_by_id(&[first], &HideCauses::new()).unwrap();
        assert_eq!(reader.max_edge_id().unwrap(), 0);
    }
}
