// codechi:test rit
//! Longer than its code: the three-deep case writes a base, a middle overlay and a top overlay hiding a middle edge, to
//! check ids at each depth.

mod integration {
    use std::collections::BTreeMap;

    use persistence_kit::TypedValue;
    use shared::{EdgeKind, UnresolvedReference};

    use super::super::layered_row_ids::LayeredRowIds;
    use super::super::layered_row_ids_fixture_tests::{by_id, fixture, DEPTH_ONE};
    use crate::database::test_store::{edge, file, node, reference, writer};
    use crate::{LayeredStore, StoreBatch, StoreError};

    #[test]
    fn zit_the_edge_lists_answer_the_merged_view_in_layered_ids() {
        let (_dir, layer) = fixture("layered-store-row-ids");
        let out = [
            (1, edge("a", "b", EdgeKind::Calls, Some(1))),
            (3, edge("b", "a", EdgeKind::Calls, Some(3))),
            (DEPTH_ONE + 1, edge("n", "b", EdgeKind::Calls, Some(4))),
        ];
        assert_eq!(by_id(layer.edges_out_of_with_ids(&["a", "b", "g", "n"]).unwrap()), out);
        let into_b = [(1, edge("a", "b", EdgeKind::Calls, Some(1))), (DEPTH_ONE + 1, edge("n", "b", EdgeKind::Calls, Some(4)))];
        assert_eq!(by_id(layer.edges_into_with_ids(&["b"]).unwrap()), into_b);
        assert_eq!(by_id(layer.edges_into_with_ids(&["a"]).unwrap()), [(3, edge("b", "a", EdgeKind::Calls, Some(3)))]);
    }

    /// A base with node `b`; a middle overlay with node `m`, call edges `m -> b` lines 1 and 2 (its rows 1 and 2) and
    /// the reference `middle-ref` (its row 1); a top overlay hiding `m -> b` line 2, with node `t` and the call edge
    /// `t -> m` line 3 (its row 1). Middle rows answer at depth 1, top rows at depth 2.
    #[test]
    fn zit_a_top_layer_answers_a_middle_layer_row_by_its_middle_id() {
        let (dir, base) = writer("layered-row-ids-three-deep");
        base.write_batch(&StoreBatch { nodes: &[node("b", "b", "b.ts", 1)], files: &[file("b.ts", "b")], ..Default::default() })
            .unwrap();
        let middle = LayeredStore::create(&dir.join("middle.db"), Box::new(base)).unwrap();
        let middle_edges = [edge("m", "b", EdgeKind::Calls, Some(1)), edge("m", "b", EdgeKind::Calls, Some(2))];
        let middle_refs = [reference("m", "middle-ref", "m.ts")];
        let middle_nodes = [node("m", "m", "m.ts", 1)];
        let middle_files = [file("m.ts", "m")];
        let batch = StoreBatch { nodes: &middle_nodes, files: &middle_files, edges: &middle_edges, references: &middle_refs };
        middle.overlay.write_batch(&batch).unwrap();
        let top = LayeredStore::create(&dir.join("top.db"), Box::new(middle)).unwrap();
        top.overlay
            .write_transaction(|rows| {
                let text = |s: &str| TypedValue::Text(s.into());
                let hidden = BTreeMap::from([
                    ("source".into(), text("m")),
                    ("target".into(), text("b")),
                    ("kind".into(), text("calls")),
                    ("line".into(), TypedValue::Int(2)),
                    ("col".into(), TypedValue::Int(-1)),
                ]);
                rows.insert("edge_overrides", hidden).map_err(StoreError::Kit)?;
                Ok(())
            })
            .unwrap();
        let top_edges = [edge("t", "m", EdgeKind::Calls, Some(3))];
        let top_batch = StoreBatch { nodes: &[node("t", "t", "t.ts", 1)], files: &[file("t.ts", "t")], edges: &top_edges, ..Default::default() };
        top.overlay.write_batch(&top_batch).unwrap();
        let depth_two = 2 * DEPTH_ONE;
        assert_eq!(top.edge_by_row_id(DEPTH_ONE + 1).unwrap(), Some(edge("m", "b", EdgeKind::Calls, Some(1))));
        assert_eq!(top.edge_by_row_id(DEPTH_ONE + 2).unwrap(), None);
        assert_eq!(top.edge_by_row_id(depth_two + 1).unwrap(), Some(edge("t", "m", EdgeKind::Calls, Some(3))));
        let middle_ref = UnresolvedReference { row_id: Some(DEPTH_ONE + 1), ..reference("m", "middle-ref", "m.ts") };
        assert_eq!(top.reference_by_row_id(DEPTH_ONE + 1).unwrap(), Some(middle_ref));
        let out = [(DEPTH_ONE + 1, edge("m", "b", EdgeKind::Calls, Some(1))), (depth_two + 1, edge("t", "m", EdgeKind::Calls, Some(3)))];
        assert_eq!(by_id(top.edges_out_of_with_ids(&["m", "t"]).unwrap()), out);
    }

    #[test]
    fn zit_node_targets_by_names_keeps_visible_row_ids_across_a_rename() {
        let (_dir, layer) = fixture("layered-node-targets");
        let nodes = [node("b", "renamed", "b.ts", 2)];
        crate::FileWrites::write_batch(&layer, &StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
        let mut targets = layer.node_targets_by_names(&["a", "g", "renamed", "n"]).unwrap();
        targets.sort();
        assert_eq!(targets, [
            (1, "a".into(), "a".into()),
            (2, "b".into(), "renamed".into()),
            (1_099_511_627_777, "n".into(), "n".into()),
        ]);
        assert!(layer.node_targets_by_names(&["b"]).unwrap().is_empty());
    }
}
