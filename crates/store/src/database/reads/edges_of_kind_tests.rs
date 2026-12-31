// codechi:test zit
//! `Store::edges_of_kind`: kind filtering and row order across the whole graph.

mod integration {
    use ::shared::EdgeKind;
    use crate::database::test_store::{edge, node, seeded, writer};
    use crate::database::{Store, StoreBatch};
    use crate::test_dir::TestDir;

    fn interleaved_store(label: &str) -> (TestDir, Store) {
        let (dir, store) = writer(label);
        let nodes = [
            node("z", "z", "z.ts", 1),
            node("a", "a", "a.ts", 1),
            node("m", "m", "m.ts", 1),
            node("b", "b", "b.ts", 1),
        ];
        let edges = [
            edge("z", "a", EdgeKind::References, Some(1)),
            edge("a", "z", EdgeKind::Calls, Some(2)),
            edge("m", "z", EdgeKind::Imports, Some(5)),
            edge("m", "b", EdgeKind::References, Some(3)),
            edge("b", "m", EdgeKind::Calls, Some(4)),
        ];
        store.write_batch(&StoreBatch {
            nodes: &nodes,
            edges: &edges,
            references: &[],
            files: &[],
        }).expect("seed interleaved edges");
        (dir, store)
    }

    #[test]
    fn zit_edges_of_kind_selects_one_kind_across_sources() {
        let (_dir, store) = seeded("edges-of-kind-one");
        assert_eq!(store.edges_of_kind(&[EdgeKind::Calls]).unwrap(), [
            edge("a1", "b1", EdgeKind::Calls, Some(2)),
            edge("a2", "b1", EdgeKind::Calls, Some(6)),
            edge("b1", "a2", EdgeKind::Calls, None),
        ]);
    }

    #[test]
    fn zit_edges_of_kind_selects_the_union_of_kinds() {
        let (_dir, store) = interleaved_store("edges-of-kind-union");
        assert_eq!(store.edges_of_kind(&[EdgeKind::Calls, EdgeKind::References]).unwrap(), [
            edge("z", "a", EdgeKind::References, Some(1)),
            edge("a", "z", EdgeKind::Calls, Some(2)),
            edge("m", "b", EdgeKind::References, Some(3)),
            edge("b", "m", EdgeKind::Calls, Some(4)),
        ]);
    }

    #[test]
    fn zit_edges_of_kind_returns_no_edges_for_an_absent_kind() {
        let (_dir, store) = seeded("edges-of-kind-absent");
        assert!(store.edges_of_kind(&[EdgeKind::Imports]).unwrap().is_empty());
    }

    #[test]
    fn zit_edges_of_kind_preserves_row_order_when_filtered() {
        let (_dir, store) = interleaved_store("edges-of-kind-row-order");
        let edges = store.edges_of_kind(&[EdgeKind::References, EdgeKind::Calls]).unwrap();
        let sequence: Vec<_> = edges.iter().map(|e| (e.source.as_str(), e.target.as_str(), e.kind)).collect();
        assert_eq!(sequence, [
            ("z", "a", EdgeKind::References),
            ("a", "z", EdgeKind::Calls),
            ("m", "b", EdgeKind::References),
            ("b", "m", EdgeKind::Calls),
        ]);
    }

    #[test]
    fn zit_edges_of_kind_with_no_kinds_returns_all_in_row_order() {
        let (_dir, store) = interleaved_store("edges-of-kind-all");
        let edges = store.edges_of_kind(&[]).unwrap();
        let sequence: Vec<_> = edges.iter().map(|e| (e.source.as_str(), e.target.as_str(), e.kind)).collect();
        assert_eq!(sequence, [
            ("z", "a", EdgeKind::References),
            ("a", "z", EdgeKind::Calls),
            ("m", "z", EdgeKind::Imports),
            ("m", "b", EdgeKind::References),
            ("b", "m", EdgeKind::Calls),
        ]);
    }
}
