// codechi:test zit
mod integration {
    use shared::EdgeKind;

    use crate::database::overlay::layered_row_ids::LayeredRowIds;
    use crate::database::test_store::{edge, file, node, writer};
    use crate::test_dir::TestDir;
    use crate::{EdgeKey, EdgeReads, EdgeWrites, FileWrites, IndexLayer, LayeredStore, NodePair, StoreBatch};

    fn shifted(label: &str) -> (TestDir, LayeredStore) {
        let (dir, base) = writer(label);
        let nodes = [
            node("old", "target", "a.ts", 1),
            node("same", "same", "a.ts", 4),
            node("b", "caller_b", "b.ts", 1),
            node("c", "caller_c", "c.ts", 1),
        ];
        let edges = [
            edge("b", "old", EdgeKind::Calls, Some(1)),
            edge("b", "old", EdgeKind::Calls, Some(2)),
            edge("c", "old", EdgeKind::References, Some(3)),
        ];
        let files = [file("a.ts", "old"), file("b.ts", "b"), file("c.ts", "c")];
        base.write_batch(&StoreBatch { nodes: &nodes, edges: &edges, files: &files, ..Default::default() }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let nodes = [node("new", "target", "a.ts", 2), node("same", "same", "a.ts", 4)];
        let files = [file("a.ts", "new")];
        FileWrites::replace_file_rows(&layer, &["a.ts"], &StoreBatch { nodes: &nodes, files: &files, ..Default::default() }).unwrap();
        (dir, layer)
    }

    fn pair(layer: &str, base: &str) -> NodePair {
        NodePair { layer_node_id: layer.into(), base_node_id: base.into() }
    }

    #[test]
    fn zit_a_one_line_shift_keeps_incoming_callers_through_the_pair() {
        let (_dir, layer) = shifted("pairs-callers");
        let before = layer.content_revision().unwrap();
        assert_eq!(layer.replace_node_pairs("a.ts", &[pair("new", "old")]).unwrap(), 1);
        assert!(layer.content_revision().unwrap() > before);
        let expected = [
            edge("b", "new", EdgeKind::Calls, Some(1)),
            edge("b", "new", EdgeKind::Calls, Some(2)),
            edge("c", "new", EdgeKind::References, Some(3)),
        ];
        let mut into = layer.edges_in("new", &[]).unwrap();
        into.sort_by_key(|e| e.line);
        assert_eq!(into, expected);
        let mut batch = layer.edges_into(&["new"], &[]).unwrap();
        batch.sort_by_key(|e| e.line);
        assert_eq!(batch, expected);
        let mut ids = layer.edges_into_with_ids(&["new"]).unwrap();
        ids.sort_by_key(|(id, _)| *id);
        assert_eq!(ids, [(1, expected[0].clone()), (2, expected[1].clone()), (3, expected[2].clone())]);
        assert_eq!(layer.edge_by_row_id(1).unwrap(), Some(expected[0].clone()));
        assert!(layer.edges_in("old", &[]).unwrap().is_empty());
        assert_eq!(layer.edges_out("b", &[]).unwrap(), expected[..2]);
        let mut out = layer.edges_out_of(&["b", "c"], &[]).unwrap();
        out.sort_by_key(|e| e.line);
        assert_eq!(out, expected);
        let mut all = layer.edges_of_kind(&[]).unwrap();
        all.sort_by_key(|e| e.line);
        assert_eq!(all, expected);
        let written = layer.overlay.write_batch(&StoreBatch { edges: &[expected[0].clone()], ..Default::default() }).unwrap();
        assert_eq!(written.edges, 1);
        let mut ids = layer.edges_into_with_ids(&["new"]).unwrap();
        ids.sort_by_key(|(id, _)| *id);
        assert_eq!(ids, [(1, expected[0].clone()), (2, expected[1].clone()), (3, expected[2].clone())]);
    }

    #[test]
    fn zit_replace_node_pairs_records_only_pairs_below_as_they_stand() {
        let (_dir, layer) = shifted("pairs-validation");
        FileWrites::write_batch(&layer, &StoreBatch { nodes: &[node("d", "d", "d.ts", 1)], files: &[file("d.ts", "d")], ..Default::default() }).unwrap();
        assert_eq!(layer.replace_node_pairs("a.ts", &[pair("new", "old")]).unwrap(), 1);
        assert_eq!(layer.replace_node_pairs("a.ts", &[
            pair("new", "b"), pair("d", "old"), pair("same", "same"),
        ]).unwrap(), 0);
        assert!(layer.edges_in("new", &[]).unwrap().is_empty());
        assert_eq!(layer.replace_node_pairs("a.ts", &[pair("new", "old"), pair("new", "c")]).unwrap(), 1);
        assert_eq!(layer.edges_in("new", &[]).unwrap().len(), 3);
    }

    #[test]
    fn zit_an_override_is_addressed_by_its_key_below() {
        let (dir, layer) = shifted("pairs-override");
        layer.replace_node_pairs("a.ts", &[pair("new", "old")]).unwrap();
        let shown = edge("b", "new", EdgeKind::Calls, Some(1));
        assert_eq!(EdgeWrites::delete_edges_by_key(&layer, &[EdgeKey::from(&shown)]).unwrap(), 1);
        let raw = rusqlite::Connection::open(dir.join("overlay.db")).unwrap();
        let key: (String, String, String, i64, i64) = raw.query_row(
            "SELECT source, target, kind, line, col FROM edge_overrides", [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?)),
        ).unwrap();
        assert_eq!(key, ("b".into(), "old".into(), "calls".into(), 1, -1));
        assert!(!layer.edges_in("new", &[]).unwrap().contains(&shown));
        assert!(!layer.edges_into(&["new"], &[]).unwrap().contains(&shown));
        assert!(!layer.edges_into_with_ids(&["new"]).unwrap().iter().any(|(id, _)| *id == 1));
        assert!(!layer.edges_out("b", &[]).unwrap().contains(&shown));
        assert!(!layer.edges_out_of(&["b"], &[]).unwrap().contains(&shown));
        assert!(!layer.edges_of_kind(&[]).unwrap().contains(&shown));
        assert_eq!(layer.edge_by_row_id(1).unwrap(), None);
    }

    #[test]
    fn zit_answers_unchanged_without_pairs() {
        let (dir, base) = writer("pairs-unchanged");
        let nodes = [node("same", "same", "a.ts", 1), node("b", "b", "b.ts", 1), node("c", "c", "c.ts", 1)];
        let edges = [edge("b", "same", EdgeKind::Calls, Some(1)), edge("same", "b", EdgeKind::Calls, Some(2)), edge("b", "c", EdgeKind::Calls, Some(3))];
        let files = [file("a.ts", "old"), file("b.ts", "b"), file("c.ts", "c")];
        base.write_batch(&StoreBatch { nodes: &nodes, edges: &edges, files: &files, ..Default::default() }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        FileWrites::replace_file_rows(&layer, &["a.ts"], &StoreBatch { nodes: &[node("same", "same", "a.ts", 1)], files: &[file("a.ts", "new")], ..Default::default() }).unwrap();
        assert_eq!(layer.edges_in("same", &[]).unwrap(), [edges[0].clone()]);
        assert!(layer.edges_out("same", &[]).unwrap().is_empty());
        assert_eq!(layer.edges_in("c", &[]).unwrap(), [edges[2].clone()]);
    }

    #[test]
    #[ignore = "waits on sync's catch-up overrides (designer #30239); sync un-ignores it"]
    fn zit_an_edge_below_into_a_replaced_node_with_no_pair_is_hidden() {
        let (_dir, layer) = shifted("pairs-no-pair");
        assert!(layer.edges_in("old", &[]).unwrap().is_empty());
        assert!(layer.edges_into(&["old"], &[]).unwrap().is_empty());
        assert!(layer.edges_out("b", &[]).unwrap().is_empty());
    }
}
