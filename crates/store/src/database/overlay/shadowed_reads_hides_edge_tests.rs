// codechi:test rit
use shared::EdgeKind;

use super::shadowed_reads_fixture_tests::shadow;
use crate::database::test_store::edge;

#[test]
fn hides_only_edges_from_a_path_hidden_source_or_with_an_overridden_key() {
    let shadow = shadow();
    assert!(shadow.hides_edge(&edge("gone", "x", EdgeKind::Calls, None)));
    let incoming = edge("x", "gone", EdgeKind::Calls, None);
    assert!(!shadow.hides_edge(&incoming));
    let shadow = shadow.with_pairs(vec![crate::NodePair { base_node_id: "gone".into(), layer_node_id: "new".into() }]);
    assert!(!shadow.hides_edge(&incoming));
    assert!(shadow.hides_edge(&edge("x", "y", EdgeKind::Calls, Some(3))));
    assert!(!shadow.hides_edge(&edge("x", "y", EdgeKind::Calls, Some(4))));
    assert!(!shadow.hides_edge(&edge("x", "y", EdgeKind::References, Some(3))));
}

#[test]
fn a_replaced_nodes_edges_stay() {
    let shadow = shadow();
    assert!(!shadow.hides_edge(&edge("moved", "x", EdgeKind::Calls, None)));
    assert!(!shadow.hides_edge(&edge("x", "moved", EdgeKind::Calls, None)));
}
