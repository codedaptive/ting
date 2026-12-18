// codechi:test rit
//! Synthesis registry row API (fork 4fdda779, callback-synthesizer.ts:5352).

use std::collections::BTreeSet;

use super::{StoreSynthesisGraph, SynthPass};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::TempStore;
use ::shared::{Edge, EdgeKind, Language, Provenance};

#[test]
#[ignore = "wider than a unit test: opens a real store on disk"]
fn a_pass_holds_its_name_language_gate_and_edge_producer() {
    let pass = SynthPass {
        name: "fieldEdges",
        gate: |languages| languages.contains(&Language::Swift),
        run: |_, _| {
            vec![Edge {
                source: "dispatch".into(),
                target: "callback".into(),
                kind: EdgeKind::Calls,
                metadata: None,
                line: Some(4),
                column: None,
                provenance: Some(Provenance::Heuristic),
            }]
        },
    };
    assert_eq!(pass.name, "fieldEdges");
    assert!(!(pass.gate)(&BTreeSet::new()));
    assert!((pass.gate)(&BTreeSet::from([Language::Swift])));
    let temp = TempStore::new("synth-pass");
    let edges = (pass.run)(
        &StoreSynthesisGraph::new(&temp.store),
        &MemoryContext::default(),
    );
    assert_eq!(edges.len(), 1);
    assert_eq!(edges[0].source, "dispatch");
    assert_eq!(edges[0].target, "callback");
}
