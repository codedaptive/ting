// codechi:test zit
mod integration {
    use super::super::overlay_fixture_tests::fixture;

    use shared::EdgeKind;

    use crate::database::test_store::{edge, writer};
    use crate::{CountReads, LayeredStore, StoreBatch};

    #[test]
    fn zit_counts_include_an_edge_onto_a_pair_and_an_edge_into_an_absent_target() {
        use crate::database::test_store::{file, node};
        use crate::{EdgeReads, FileWrites};

        let (dir, base) = writer("hidden-edges-absent-target");
        let absent = edge("source", "ghost", EdgeKind::Calls, Some(2));
        base.write_batch(&StoreBatch {
            nodes: &[node("source", "source", "b.ts", 1), node("old", "target", "a.ts", 1)],
            files: &[file("a.ts", "old"), file("b.ts", "b")],
            edges: &[edge("source", "old", EdgeKind::Calls, Some(1)), absent.clone()], ..Default::default()
        }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        FileWrites::replace_file_rows(&layer, &["a.ts"], &StoreBatch {
            nodes: &[node("new", "target", "a.ts", 2)], files: &[file("a.ts", "new")], ..Default::default()
        }).unwrap();
        assert_eq!(layer.edges_of_kind(&[]).unwrap(), [edge("source", "new", EdgeKind::Calls, Some(1)), absent]);
        assert_eq!(layer.counts().unwrap().edges, 2);
        assert_eq!(layer.edge_kind_counts().unwrap().iter().map(|(_, count)| count).sum::<usize>(), 2);
    }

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
        assert_eq!(duplicates, [
            edge("b2", "b1", EdgeKind::References, Some(4)),
            edge("b1", "old-a", EdgeKind::Calls, Some(1)),
        ]);
    }

    #[test]
    fn zit_hidden_edges() {
        let f = fixture("hidden-edges");
        let shadow = f.layer.shadowed_reads().unwrap();
        let (edges, duplicates) = f.layer.hidden_edges_and_duplicates(&shadow).unwrap();
        let mut edge_lines: Vec<_> = edges.iter().map(|e| e.line).collect();
        edge_lines.sort();
        assert_eq!(edge_lines, [Some(2), Some(3)]);
        assert_eq!(duplicates.iter().map(|e| e.line).collect::<Vec<_>>(), [Some(4)]);
    }
}
