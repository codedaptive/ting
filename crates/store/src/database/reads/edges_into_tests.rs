// codechi:test zit
//! `Store::edges_into`: incoming edges of many nodes.

mod integration {
    use ::shared::EdgeKind;
    use crate::database::test_store::{edge, node, seeded, writer};
    use crate::database::{Store, StoreBatch};
    use crate::test_dir::TestDir;

    fn ordered_edges_store(label: &str) -> (TestDir, Store) {
        let (dir, store) = writer(label);
        let nodes = [
            node("z", "z", "z.ts", 1),
            node("a", "a", "a.ts", 1),
            node("m", "m", "m.ts", 1),
            node("t", "t", "t.ts", 1),
            node("u", "u", "u.ts", 1),
        ];
        let edges = [
            edge("z", "t", EdgeKind::Calls, Some(1)),
            edge("a", "t", EdgeKind::Calls, Some(2)),
            edge("m", "t", EdgeKind::Calls, Some(3)),
            edge("z", "u", EdgeKind::References, Some(4)),
            edge("m", "t", EdgeKind::References, Some(5)),
            edge("a", "u", EdgeKind::Calls, Some(6)),
            edge("m", "u", EdgeKind::Calls, Some(7)),
            edge("z", "t", EdgeKind::Imports, Some(8)),
        ];
        store.write_batch(&StoreBatch {
            nodes: &nodes,
            edges: &edges,
            references: &[],
            files: &[],
        }).expect("seed edges");
        (dir, store)
    }

    #[test]
    fn zit_edges_into_one_target_and_kind_preserves_insertion_order() {
        let (_dir, store) = ordered_edges_store("edges-into-one-order");
        let edges = store.edges_into(&["t"], &[EdgeKind::Calls]).expect("read");
        let sources: Vec<_> = edges.iter().map(|edge| edge.source.as_str()).collect();
        assert_eq!(sources, ["z", "a", "m"]);
    }

    #[test]
    fn zit_edges_into_orders_by_target_then_kind_then_insertion() {
        let (_dir, store) = ordered_edges_store("edges-into-multiple-order");
        let edges = store.edges_into(
            &["u", "t"],
            &[EdgeKind::References, EdgeKind::Imports, EdgeKind::Calls],
        ).expect("read");
        let sequence: Vec<_> = edges.iter().map(|edge| (edge.target.as_str(), edge.kind, edge.source.as_str())).collect();
        assert_eq!(sequence, [
            ("t", EdgeKind::Calls, "z"),
            ("t", EdgeKind::Calls, "a"),
            ("t", EdgeKind::Calls, "m"),
            ("t", EdgeKind::Imports, "z"),
            ("t", EdgeKind::References, "m"),
            ("u", EdgeKind::Calls, "a"),
            ("u", EdgeKind::Calls, "m"),
            ("u", EdgeKind::References, "z"),
        ]);
    }

    #[test]
    fn zit_collects_the_incoming_edges_of_every_target() {
        let (_dir, store) = seeded("edges-into");
        assert_eq!(store.edges_into(&["b1", "a1"], &[]).expect("read").len(), 3);
        assert!(store.edges_into(&[], &[]).expect("read").is_empty());
    }
}
