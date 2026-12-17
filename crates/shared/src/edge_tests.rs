// codechi:test zut
//! `Edge` JSON shape and round trip.

use super::{Edge, EdgeKind, Provenance};

#[test]
fn an_edge_round_trips_and_omits_absent_optionals() {
    let edge = Edge {
        source: "a".into(),
        target: "b".into(),
        kind: EdgeKind::Calls,
        metadata: None,
        line: Some(12),
        column: None,
        provenance: Some(Provenance::TreeSitter),
    };
    let json = serde_json::to_value(&edge).unwrap();
    assert_eq!(json["provenance"], "tree-sitter");
    assert!(json.get("metadata").is_none() && json.get("column").is_none());
    let back: Edge = serde_json::from_value(json).unwrap();
    assert_eq!(back, edge);
}
