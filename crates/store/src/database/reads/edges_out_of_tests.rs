// codechi:test zit
//! `Store::edges_out_of`: outgoing edges of many nodes.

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
            edge("t", "z", EdgeKind::Calls, Some(1)),
            edge("t", "a", EdgeKind::Calls, Some(2)),
            edge("t", "m", EdgeKind::Calls, Some(3)),
            edge("u", "z", EdgeKind::References, Some(4)),
            edge("t", "m", EdgeKind::References, Some(5)),
            edge("u", "a", EdgeKind::Calls, Some(6)),
            edge("u", "m", EdgeKind::Calls, Some(7)),
            edge("t", "z", EdgeKind::Imports, Some(8)),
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
    fn zit_edges_out_of_one_source_and_kind_preserves_insertion_order() {
        let (_dir, store) = ordered_edges_store("edges-out-of-one-order");
        let edges = store.edges_out_of(&["t"], &[EdgeKind::Calls]).expect("read");
        let targets: Vec<_> = edges.iter().map(|edge| edge.target.as_str()).collect();
        assert_eq!(targets, ["z", "a", "m"]);
    }

    #[test]
    fn zit_edges_out_of_orders_by_source_then_kind_then_insertion() {
        let (_dir, store) = ordered_edges_store("edges-out-of-multiple-order");
        let edges = store.edges_out_of(
            &["u", "t"],
            &[EdgeKind::References, EdgeKind::Imports, EdgeKind::Calls],
        ).expect("read");
        let sequence: Vec<_> = edges.iter().map(|edge| (edge.source.as_str(), edge.kind, edge.target.as_str())).collect();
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
    fn zit_edges_out_of_with_no_kinds_orders_all_edges() {
        let (_dir, store) = ordered_edges_store("edges-out-of-all-order");
        let edges = store.edges_out_of(&["u", "t"], &[]).expect("read");
        let sequence: Vec<_> = edges.iter().map(|edge| (edge.source.as_str(), edge.kind, edge.target.as_str())).collect();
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
    fn zit_collects_the_outgoing_edges_of_every_source() {
        let (_dir, store) = seeded("edges-out-of");
        assert_eq!(
            store.edges_out_of(&["a1", "a2"], &[]).expect("read").len(),
            3
        );
        assert_eq!(
            store
                .edges_out_of(&["a1", "a2"], &[EdgeKind::Calls])
                .expect("read")
                .len(),
            2
        );
    }
}
