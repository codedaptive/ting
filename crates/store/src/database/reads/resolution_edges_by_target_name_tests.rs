// codechi:test zit
//! `Store::resolution_edges_by_target_name`: the fork's selection, ceiling, exclusions and order.

mod integration {
    use ::shared::EdgeKind;
    use ::shared::Language;
    use ::shared::Provenance;
    use crate::database::test_store::edge;
    use crate::database::test_store::node;
    use crate::database::test_store::seeded;
    use crate::database::test_store::writer;
    use crate::database::StoreBatch;

    #[test]
    fn zit_reads_edges_into_nodes_of_the_names_with_their_source_file() {
        let (_dir, store) = seeded("by-target-name");
        let found = store
            .resolution_edges_by_target_name(&["Beta"], 500, None)
            .expect("read");
        assert_eq!(found.len(), 1);
        assert_eq!(
            (found[0].edge.source.as_str(), found[0].edge.target.as_str()),
            ("b1", "a2")
        );
        assert_eq!(found[0].source_file_path, "b.ts");
        assert_eq!(found[0].source_language, Language::Typescript);
        assert!(found[0].edge_id > 0);
        assert!(store
            .resolution_edges_by_target_name(&[], 500, None)
            .expect("read")
            .is_empty());
        assert!(store
            .resolution_edges_by_target_name(&["beta"], 500, None)
            .expect("read")
            .is_empty());
    }

    #[test]
    fn zit_orders_by_name_then_target_row_then_kind_then_edge_id() {
        let (_dir, store) = writer("by-target-order");
        let nodes = [
            node("t2", "zed", "t.ts", 1),
            node("t1", "alpha", "t.ts", 2),
            node("t3", "alpha", "t.ts", 3),
            node("s", "s", "s.ts", 1),
        ];
        // Written so that edge id order differs from the expected order.
        let edges = [
            edge("s", "t3", EdgeKind::Calls, Some(1)),
            edge("s", "t2", EdgeKind::Calls, Some(2)),
            edge("s", "t1", EdgeKind::References, Some(3)),
            edge("s", "t1", EdgeKind::Calls, Some(4)),
            edge("s", "t1", EdgeKind::Calls, Some(5)),
        ];
        store
            .write_batch(&StoreBatch {
                nodes: &nodes,
                edges: &edges,
                ..StoreBatch::default()
            })
            .expect("write");
        let found = store
            .resolution_edges_by_target_name(&["zed", "alpha"], 500, None)
            .expect("read");
        let lines: Vec<Option<u32>> = found.iter().map(|e| e.edge.line).collect();
        // alpha: t1 (row 2): calls 4, 5, then references 3; t3 (row 3): 1. zed: 2.
        assert_eq!(lines, [Some(4), Some(5), Some(3), Some(1), Some(2)]);
    }

    #[test]
    fn zit_leaves_out_heuristic_edges_and_edges_from_missing_sources() {
        let (_dir, store) = writer("by-target-skip");
        let nodes = [node("t", "alpha", "t.ts", 1), node("s", "s", "s.ts", 1)];
        let mut synthesized = edge("s", "t", EdgeKind::Calls, Some(1));
        synthesized.provenance = Some(Provenance::Heuristic);
        let mut resolved = edge("s", "t", EdgeKind::Calls, Some(2));
        resolved.provenance = Some(Provenance::TreeSitter);
        let dangling = edge("gone", "t", EdgeKind::Calls, Some(3));
        let edges = [
            synthesized,
            resolved,
            dangling,
            edge("s", "t", EdgeKind::Calls, Some(4)),
        ];
        store
            .write_batch(&StoreBatch {
                nodes: &nodes,
                edges: &edges,
                ..StoreBatch::default()
            })
            .expect("write");
        let found = store
            .resolution_edges_by_target_name(&["alpha"], 500, None)
            .expect("read");
        let lines: Vec<Option<u32>> = found.iter().map(|e| e.edge.line).collect();
        assert_eq!(lines, [Some(2), Some(4)]);
        // The dangling edge counts toward the ceiling (3 > 2) as the fork's count joins only the target.
        assert!(store
            .resolution_edges_by_target_name(&["alpha"], 2, None)
            .expect("read")
            .is_empty());
    }

    #[test]
    fn zit_a_name_over_the_ceiling_is_left_out_counting_only_up_to_the_given_edge() {
        let (_dir, store) = seeded("by-target-ceiling");
        // alpha has three edges into it (a1 -> b1, a2 -> b1, a2 -> a1), Beta one.
        let names = ["alpha", "Beta"];
        let found = store
            .resolution_edges_by_target_name(&names, 2, None)
            .expect("read");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].edge.target, "a2");
        let all = store
            .resolution_edges_by_target_name(&names, 500, None)
            .expect("read");
        let first = all.iter().map(|e| e.edge_id).min().expect("an edge");
        // Counting only the first edge (a1 -> b1, into alpha): alpha stays under 2 and all three of its edges come
        // back; Beta has no counted edge, so the fork's GROUP BY gives it no row and it is left out.
        let counted = store
            .resolution_edges_by_target_name(&names, 2, Some(first))
            .expect("read");
        assert_eq!(counted.len(), 3);
        assert!(counted.iter().all(|e| e.edge.target != "a2"));
    }
}
