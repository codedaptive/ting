#[path = "../../graph/tests/support/rows.rs"]
mod support;

use serde_json::{json, Value};

use ::shared::EdgeKind;
use ::shared::Provenance;
use graph_hops::describe_synthesized_hop;
use graph_hops::SynthesizedHop;
use shared::Edge;
use support::edge;

const AT: &str = "src/wire.ts:7";

fn hop_of(metadata: Value) -> Option<SynthesizedHop> {
    let mut meta = json!({ "registeredAt": AT });
    meta.as_object_mut().unwrap().extend(metadata.as_object().unwrap().clone());
    describe_synthesized_hop(Some(&synthesized_edge("a", "b", EdgeKind::Calls, meta)))
}

fn reads(metadata: Value, summary: &str, detail: &str) {
    let want = SynthesizedHop { summary: summary.into(), detail: detail.into(), registered_at: Some(AT.into()) };
    assert_eq!(hop_of(metadata.clone()), Some(want), "{metadata}");
}

#[test]
fn is_none_for_a_static_edge_and_for_a_heuristic_edge_no_synthesizer_made() {
    let mut parsed = edge("a", "b", EdgeKind::Calls, None);
    parsed.provenance = Some(Provenance::TreeSitter);
    assert_eq!(describe_synthesized_hop(Some(&parsed)), None);
    let mut no_provenance =
        synthesized_edge("a", "b", EdgeKind::Calls, json!({"synthesizedBy": "callback", "via": "on"}));
    no_provenance.provenance = None;
    assert_eq!(describe_synthesized_hop(Some(&no_provenance)), None);
    assert_eq!(hop_of(json!({"confidence": 0.5})), None);
    assert_eq!(hop_of(json!({"synthesizedBy": 7})), None);
    assert_eq!(describe_synthesized_hop(None), None);
}

#[test]
fn registered_at_is_kept_only_when_it_is_a_string() {
    let e = synthesized_edge("a", "b", EdgeKind::Calls, json!({"synthesizedBy": "react-render", "registeredAt": 4}));
    assert_eq!(describe_synthesized_hop(Some(&e)).unwrap().registered_at, None);
}

/// A heuristic (synthesized) edge carrying `metadata`.
fn synthesized_edge(source: &str, target: &str, kind: EdgeKind, metadata: serde_json::Value) -> Edge {
    Edge {
        provenance: Some(Provenance::Heuristic),
        metadata: metadata.as_object().cloned(),
        ..edge(source, target, kind, None)
    }
}

#[test]
fn dispatch_labels_identify_the_mechanism_even_for_an_unknown_synthesizer() {
    reads(json!({"synthesizedBy":"interface-impl","via":"handle"}), "interface → impl", "");
    reads(json!({"synthesizedBy":"new-rule"}), "new rule", "");
}
