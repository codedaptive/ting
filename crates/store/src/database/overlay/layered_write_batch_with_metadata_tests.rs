// codechi:test rit
mod integration {
    use shared::EdgeKind;

    use crate::database::test_store::{edge, file, node, writer};
    use crate::{BatchReport, LayeredStore, Store, StoreBatch};

    #[test]
    fn zit_rows_and_metadata_land_in_overlay_only() {
        let (dir, base) = writer("layered-batch-metadata");
        let base_nodes = [node("a1", "alpha", "a.ts", 1), node("a2", "beta", "a.ts", 2)];
        let base_edge = edge("a1", "a2", EdgeKind::Calls, Some(1));
        base.write_batch(&StoreBatch {
            nodes: &base_nodes, edges: &[base_edge.clone()], files: &[file("a.ts", "h1")], ..Default::default()
        }).unwrap();
        let base_path = base.path().to_path_buf();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();

        let report = layer.write_batch_with_metadata(&StoreBatch {
            nodes: &[node("b1", "gamma", "b.ts", 1)], edges: &[base_edge], files: &[file("b.ts", "hb")],
            ..Default::default()
        }, &[("k1", "v1"), ("k2", "v2")], 7).unwrap();

        assert_eq!(report, BatchReport { nodes: 1, duplicate_edges: 1, files: 1, ..Default::default() });
        assert_eq!(layer.overlay.file_by_path("b.ts").unwrap(), Some(file("b.ts", "hb")));
        assert_eq!(layer.overlay.nodes_by_file("b.ts").unwrap(), [node("b1", "gamma", "b.ts", 1)]);
        for (key, value) in [("k1", "v1"), ("k2", "v2")] {
            assert_eq!(layer.overlay.metadata(key).unwrap().as_deref(), Some(value), "{key}");
        }
        drop(layer);
        let base = Store::open_reader(&base_path).unwrap();
        assert_eq!(base.all_files().unwrap(), [file("a.ts", "h1")]);
        assert!(base.nodes_by_file("b.ts").unwrap().is_empty());
        assert_eq!(base.metadata("k1").unwrap(), None);
    }
}
