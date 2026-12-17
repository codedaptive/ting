// codechi:test zit
use std::collections::HashSet;
use ::shared::{EdgeKind, Provenance};
use crate::database::test_store::edge;
use crate::EdgeKey;

#[test]
fn maps_edge_coordinates_and_discards_metadata_and_provenance() {
    let mut input = edge("source", "target", EdgeKind::Calls, Some(17));
    input.column = Some(23);
    input.metadata = Some(serde_json::Map::new());
    input.provenance = Some(Provenance::Scip);
    let key = EdgeKey::from(&input);
    assert_eq!(key, EdgeKey {
        source: "source".into(), target: "target".into(), kind: EdgeKind::Calls,
        line: Some(17), col: Some(23),
    });
    input.metadata = None;
    input.provenance = None;
    assert_eq!(HashSet::from([key.clone(), EdgeKey::from(&input)]).len(), 1);
}

#[test]
fn maps_absent_coordinates() {
    let input = edge("a", "b", EdgeKind::References, None);
    assert_eq!(EdgeKey::from(&input), EdgeKey {
        source: "a".into(), target: "b".into(), kind: EdgeKind::References,
        line: None, col: None,
    });
}
