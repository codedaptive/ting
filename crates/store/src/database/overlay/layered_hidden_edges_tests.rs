// codechi:test zit
mod integration {
    use super::super::overlay_fixture_tests::fixture;

    use shared::EdgeKind;

    use crate::database::test_store::{edge, writer};
    use crate::{CountReads, LayeredStore, StoreBatch};

    #[test]
    fn zit_overlay_edge_write_refreshes_duplicates() {
        let (dir, base) = writer("hidden-edges-refresh");
        let edges = [edge("a", "b", EdgeKind::Calls, Some(1))];
        let batch = StoreBatch { edges: &edges, ..Default::default() };
        base.write_batch(&batch).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        assert_eq!(layer.counts().unwrap().edges, 1);
        layer.overlay.write_batch(&batch).unwrap();
        let shadow = layer.shadowed_reads().unwrap();
        let (hidden, duplicates) = layer.hidden_edges_and_duplicates(&shadow).unwrap();
        assert_eq!((hidden.len(), duplicates.len()), (0, 1));
    }

    #[test]
    fn zit_only_visible_base_edges_are_duplicates() {
        let f = fixture("hidden-source");
        f.layer.overlay.write_batch(&StoreBatch {
            edges: &[
                edge("old-a", "b1", EdgeKind::Calls, Some(2)),
                edge("b1", "old-a", EdgeKind::Calls, Some(1)),
            ],
            ..Default::default()
        }).unwrap();
        let shadow = f.layer.shadowed_reads().unwrap();
        let (_, duplicates) = f.layer.hidden_edges_and_duplicates(&shadow).unwrap();
        assert_eq!(duplicates, [edge("b2", "b1", EdgeKind::References, Some(4))]);
    }

    #[test]
    fn zit_hidden_edges() {
        let f = fixture("hidden-edges");
        let shadow = f.layer.shadowed_reads().unwrap();
        let (edges, duplicates) = f.layer.hidden_edges_and_duplicates(&shadow).unwrap();
        let mut edge_lines: Vec<_> = edges.iter().map(|e| e.line).collect();
        edge_lines.sort();
        assert_eq!(edge_lines, [Some(1), Some(2), Some(3)]);
        assert_eq!(duplicates.iter().map(|e| e.line).collect::<Vec<_>>(), [Some(4)]);
    }
}
