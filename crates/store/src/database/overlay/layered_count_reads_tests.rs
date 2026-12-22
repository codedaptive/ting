// codechi:test rit
mod integration {
    use shared::{EdgeKind, Language, NodeKind};
    use super::super::overlay_fixture_tests::fixture;
    use crate::database::test_store::{file, node, reference, seeded, writer};
    use crate::{CountReads, FileWrites, GraphCounts, LayeredStore, StoreBatch};

    #[test]
    fn zit_pending_references_count_with_stored_and_stacked_totals() {
        let (dir, base) = seeded("layered-pending");
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.write_batch(&StoreBatch {
            files: &[file("z.ts", "z")],
            nodes: &[node("z", "z", "z.ts", 1)],
            references: &[reference("z", "missing", "z.ts")],
            ..Default::default()
        }).unwrap();
        assert!(layer.stored_hidden_totals().unwrap().is_some());
        let pending = layer.pending_references_count().unwrap();
        assert_eq!(pending, 2);
        assert_eq!(pending, layer.counts().unwrap().pending_references);

        let top = LayeredStore::create(&dir.join("top.db"), Box::new(layer)).unwrap();
        top.delete_file_rows("a.ts").unwrap();
        assert!(top.stored_hidden_totals().unwrap().is_some());
        let handle = top.into_store();
        let pending = handle.pending_references_count().unwrap();
        assert_eq!(pending, 1);
        assert_eq!(pending, handle.counts().unwrap().pending_references);

        let (empty_dir, empty) = writer("layered-pending-empty-base");
        let over_empty = LayeredStore::create(&empty_dir.join("overlay.db"), Box::new(empty)).unwrap();
        over_empty.write_batch(&StoreBatch {
            files: &[file("z.ts", "z")],
            nodes: &[node("z", "z", "z.ts", 1)],
            references: &[reference("z", "missing", "z.ts")],
            ..Default::default()
        }).unwrap();
        let pending = over_empty.pending_references_count().unwrap();
        assert_eq!(pending, 1);
        assert_eq!(pending, over_empty.counts().unwrap().pending_references);
    }

    #[test]
    fn zit_merged_graph_counts_match_the_expected_rows() {
        let f = fixture("merged-counts");
        assert_eq!(f.layer.counts().unwrap(), GraphCounts { nodes: 3, edges: 2, files: 2, pending_references: 3 });
        assert_eq!(f.layer.counts().unwrap(), f.oracle.counts().unwrap());
    }

    #[test]
    fn zit_merged_node_kind_counts_match_the_expected_rows() {
        let f = fixture("merged-node-counts");
        assert_eq!(f.layer.node_kind_counts().unwrap(), [(NodeKind::Function, 3)]);
        assert_eq!(f.layer.node_kind_counts().unwrap(), f.oracle.node_kind_counts().unwrap());
    }

    #[test]
    fn zit_merged_edge_kind_counts_match_the_expected_rows() {
        let f = fixture("merged-edge-counts");
        let counts = f.layer.edge_kind_counts().unwrap();
        assert_eq!(counts.len(), 2);
        assert!(counts.contains(&(EdgeKind::Calls, 1)));
        assert!(counts.contains(&(EdgeKind::References, 1)));
        assert_eq!(counts, f.oracle.edge_kind_counts().unwrap());
    }

    #[test]
    fn zit_merged_file_language_counts_match_the_expected_rows() {
        let f = fixture("merged-language-counts");
        assert_eq!(f.layer.file_language_counts().unwrap(), [(Language::Typescript, 2)]);
        assert_eq!(f.layer.file_language_counts().unwrap(), f.oracle.file_language_counts().unwrap());
    }
}
