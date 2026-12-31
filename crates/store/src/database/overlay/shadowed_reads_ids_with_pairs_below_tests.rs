use super::shadowed_reads_fixture_tests::shadow;
use crate::NodePair;

#[test]
fn includes_requested_ids_and_their_ids_below() {
    let shadow = shadow().with_pairs(vec![NodePair { base_node_id: "gone".into(), layer_node_id: "new".into() }]);
    assert_eq!(shadow.ids_with_pairs_below(&["new", "x"]), ["new", "x", "gone"]);
    assert_eq!(shadow.ids_with_pairs_below(&["gone"]), ["gone"]);
}
