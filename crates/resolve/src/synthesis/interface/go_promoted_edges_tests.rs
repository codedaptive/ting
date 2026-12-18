// codechi:test zit
//! Promoted-method emission (fork 4fdda779, callback-synthesizer.ts:1889-1919).

use std::collections::HashSet;

use super::go_promoted_edges::go_promoted_edges;
use super::go_promotions_tests::{edge, go, seed};
use crate::synthesis::StoreSynthesisGraph;
use ::shared::{EdgeKind, NodeKind, Provenance};

mod integration {
    use super::*;

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn an_unmatched_interface_method_calls_the_promoted_method_unless_the_pair_was_seen() {
        let cls = go("S", NodeKind::Struct, "S", "s.go", 1);
        let base = go("I.Close", NodeKind::Method, "Close", "i.go", 2);
        let temp = seed(
            &[cls.clone(), go("T", NodeKind::Struct, "T", "t.go", 1), go("T.Close", NodeKind::Method, "Close", "t.go", 5)],
            &[edge("S", "T", EdgeKind::Extends, 3), edge("T", "T.Close", EdgeKind::Contains, 5)],
        );
        let graph = StoreSynthesisGraph::new(&temp.store);
        for (seen, expected) in [
            (HashSet::new(), vec![r#"I.Close>T.Close 2 {"synthesizedBy":"interface-impl","via":"Close","promotedInto":"S","registeredAt":"s.go:3"}"#]),
            (HashSet::from(["I.Close>T.Close".to_string()]), vec![]),
        ] {
            let mut seen = seen;
            let result = go_promoted_edges(&graph, &[(cls.clone(), vec![base.clone()], 40)], &mut seen);
            assert!(result.iter().all(|e| e.kind == EdgeKind::Calls && e.provenance == Some(Provenance::Heuristic)));
            let rows: Vec<_> = result
                .iter()
                .map(|e| {
                    let metadata = serde_json::to_string(e.metadata.as_ref().unwrap()).unwrap();
                    format!("{}>{} {} {metadata}", e.source, e.target, e.line.unwrap())
                })
                .collect();
            assert_eq!(rows, expected);
            assert!(seen.contains("I.Close>T.Close"));
        }
        assert!(graph.take_error().is_none());
    }
}
