// codechi:test rit
//! `keep_stored_endpoints`: an edge with an end the store does not hold is dropped and counted; the rest keep order.

use super::keep_stored_endpoints::keep_stored_endpoints;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::TempStore;
use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::store::StoreBatch;

fn edge(source: &str, target: &str) -> Edge {
    Edge {
        source: source.into(),
        target: target.into(),
        kind: EdgeKind::Calls,
        metadata: None,
        line: Some(1),
        column: Some(0),
        provenance: None,
    }
}

mod integration {
    use super::*;

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn rit_drops_edges_with_a_missing_end() {
        let t = TempStore::new("stored-endpoints");
        let f = |id: &str| {
            node(
                id,
                NodeKind::Function,
                id,
                id,
                "a.ts",
                Language::Typescript,
                1,
            )
        };
        t.store
            .write_batch(&StoreBatch {
                nodes: &[f("a"), f("b")],
                ..StoreBatch::default()
            })
            .expect("write");
        let mut dropped = 0;
        let edges = vec![
            edge("b", "a"),
            edge("a", "gone"),
            edge("gone", "b"),
            edge("a", "b"),
        ];
        let kept = keep_stored_endpoints(&t.store, edges, &mut dropped).expect("read");
        assert_eq!(kept, [edge("b", "a"), edge("a", "b")]);
        assert_eq!(dropped, 2);
        let none = keep_stored_endpoints(&t.store, Vec::new(), &mut dropped).expect("read");
        assert!(none.is_empty());
        assert_eq!(dropped, 2);
    }
}
