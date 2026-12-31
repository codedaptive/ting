// codechi:test rit
use ::shared::{Edge, EdgeKind};
use crate::database::test_store::{edge, node, seeded, writer};
use crate::{EdgeReads, Store, StoreBatch};

fn endpoints(edges: Vec<Edge>) -> Vec<(String, String)> {
    let mut result: Vec<_> = edges.into_iter().map(|edge| (edge.source, edge.target)).collect();
    result.sort();
    result
}

// These tests open a temp SQLite file.
mod integration {
    use super::*;

    #[test]
    fn zit_edges_out_selects_source_and_kind() {
        let (_dir, store) = seeded("layer-edges-out");
        assert_eq!(endpoints(<Store as EdgeReads>::edges_out(&store, "a2", &[EdgeKind::References]).unwrap()), [("a2".into(), "a1".into())]);
        assert!(<Store as EdgeReads>::edges_out(&store, "missing", &[EdgeKind::Calls]).unwrap().is_empty());
    }

    #[test]
    fn zit_edges_in_selects_target_and_kind() {
        let (_dir, store) = seeded("layer-edges-in");
        assert_eq!(endpoints(<Store as EdgeReads>::edges_in(&store, "b1", &[EdgeKind::Calls]).unwrap()), [("a1".into(), "b1".into()), ("a2".into(), "b1".into())]);
        assert!(<Store as EdgeReads>::edges_in(&store, "missing", &[EdgeKind::Calls]).unwrap().is_empty());
    }

    #[test]
    fn zit_edges_out_of_selects_multiple_sources_and_kind() {
        let (_dir, store) = seeded("layer-edges-out-of");
        assert_eq!(endpoints(<Store as EdgeReads>::edges_out_of(&store, &["a1", "a2"], &[EdgeKind::Calls]).unwrap()), [("a1".into(), "b1".into()), ("a2".into(), "b1".into())]);
        assert!(<Store as EdgeReads>::edges_out_of(&store, &[], &[EdgeKind::Calls]).unwrap().is_empty());
    }

    #[test]
    fn zit_edges_into_selects_multiple_targets_and_kind() {
        let (_dir, store) = seeded("layer-edges-into");
        assert_eq!(endpoints(<Store as EdgeReads>::edges_into(&store, &["a1", "b1"], &[EdgeKind::References]).unwrap()), [("a2".into(), "a1".into())]);
        assert!(<Store as EdgeReads>::edges_into(&store, &[], &[EdgeKind::Calls]).unwrap().is_empty());
    }

    #[test]
    fn zit_edges_of_kind_trait_selects_and_orders_like_the_inherent_read() {
        let (_dir, store) = writer("layer-edges-of-kind");
        let nodes = [node("z", "z", "z.ts", 1), node("a", "a", "a.ts", 1)];
        let edges = [
            edge("z", "a", EdgeKind::References, Some(1)),
            edge("a", "z", EdgeKind::Imports, Some(2)),
            edge("a", "z", EdgeKind::Calls, Some(3)),
            edge("z", "a", EdgeKind::Calls, Some(4)),
        ];
        store.write_batch(&StoreBatch {
            nodes: &nodes,
            edges: &edges,
            references: &[],
            files: &[],
        }).unwrap();
        let kinds = [EdgeKind::Calls, EdgeKind::References];
        let via_trait = <Store as EdgeReads>::edges_of_kind(&store, &kinds).unwrap();
        assert_eq!(via_trait, [
            edge("z", "a", EdgeKind::References, Some(1)),
            edge("a", "z", EdgeKind::Calls, Some(3)),
            edge("z", "a", EdgeKind::Calls, Some(4)),
        ]);
        assert_eq!(via_trait, store.edges_of_kind(&kinds).unwrap());
    }
}
