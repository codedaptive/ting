// codechi:test zit
//! `LayeredStore::finish_index_job`: the overlay's rows, count and mark move together; the base's count never does.

mod integration {
    use crate::database::test_store::{file, node, writer};
    use crate::{BatchReport, IndexCompletion, LayeredStore, Store, StoreBatch};

    #[test]
    fn zit_layered_finish_index_job() {
        let (dir, base) = writer("layered-finish-index-job");
        base.finish_index_job(&StoreBatch::default(), &[], 1).unwrap();
        let base_path = base.path().to_path_buf();
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
        // (case, nodes written, metadata, expected overlay count)
        for (case, nodes, metadata, count) in [
            ("rows", 1, [("indexed_at_commit", "o1")], 1),
            ("plain", 0, [("other", "x")], 2),
        ] {
            handle.begin_index_job(5).unwrap();
            let batch_nodes = [node("o1", "over", "o.ts", 1)];
            let batch_files = [file("o.ts", "ho")];
            let batch = if nodes == 0 { StoreBatch::default() } else {
                StoreBatch { nodes: &batch_nodes, files: &batch_files, ..Default::default() }
            };
            let (report, new_count) = handle.finish_index_job(&batch, &metadata, 6).unwrap();
            assert_eq!(report, BatchReport { nodes, files: nodes, ..Default::default() }, "{case}");
            assert_eq!(new_count, count, "{case}");
            assert_eq!(handle.write_count().unwrap(), count, "{case}");
            assert_eq!(handle.completion().unwrap(), IndexCompletion::Complete, "{case}");
            let base = Store::open_reader(&base_path).unwrap();
            assert_eq!(base.write_count().unwrap(), 1, "{case}: base");
            assert_eq!(base.metadata("indexed_at_commit").unwrap(), None, "{case}: base");
        }
        assert_eq!(handle.metadata("indexed_at_commit").unwrap().as_deref(), Some("o1"));
        assert_eq!(handle.nodes_by_file("o.ts").unwrap(), [node("o1", "over", "o.ts", 1)]);
    }
}
