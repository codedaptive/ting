// codechi:test rit
mod integration {
    use shared::EdgeKind;

    use crate::database::test_store::{edge, file, node, writer};
    use crate::{FileReads, LayeredStore, StoreBatch};

    #[test]
    fn zit_a_replaced_files_base_edges_no_longer_count() {
        let (dir, base) = writer("merged-dominant-replaced");
        let edges: Vec<_> = (1..=25).map(|line| edge("core", "core", EdgeKind::Calls, Some(line))).collect();
        base.write_batch(&StoreBatch {
            nodes: &[node("core", "core", "core.ts", 1)],
            edges: &edges,
            files: &[file("core.ts", "old")],
            ..Default::default()
        })
        .unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        assert_eq!(layer.dominant_file().unwrap().map(|d| (d.file_path, d.edge_count)), Some(("core.ts".into(), 25)));
        layer.overlay.write_batch(&StoreBatch {
            nodes: &[node("core2", "core", "core.ts", 1)],
            files: &[file("core.ts", "new")],
            ..Default::default()
        })
        .unwrap();
        assert_eq!(layer.dominant_file().unwrap(), None);
    }

    #[test]
    fn zit_edges_across_layers_count_for_one_file_and_test_files_are_skipped() {
        let (dir, base) = writer("merged-dominant-across");
        base.write_batch(&StoreBatch {
            nodes: &[node("lib", "lib", "lib.ts", 1), node("t", "t", "lib.test.ts", 1)],
            files: &[file("lib.ts", "l"), file("lib.test.ts", "t")],
            ..Default::default()
        })
        .unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        // The overlay holds edges between base nodes of one file, and more between the test file's nodes.
        let lib_edges = (1..=21).map(|line| edge("lib", "lib", EdgeKind::Calls, Some(line)));
        let test_edges = (1..=30).map(|line| edge("t", "t", EdgeKind::Calls, Some(line)));
        let edges: Vec<_> = lib_edges.chain(test_edges).collect();
        layer.overlay.write_batch(&StoreBatch { edges: &edges, ..Default::default() }).unwrap();
        let dominant = layer.dominant_file().unwrap().unwrap();
        assert_eq!((dominant.file_path.as_str(), dominant.edge_count, dominant.next_edge_count), ("lib.ts", 21, 0));
    }
}
