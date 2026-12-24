use shared::EdgeKind;

use super::shadowed_reads_fixture_tests::shadow;
use crate::database::test_store::edge;
use crate::NodePair;

#[test]
fn maps_only_the_target_of_a_paired_edge() {
    let shadow = shadow().with_pairs(vec![NodePair { base_node_id: "gone".into(), layer_node_id: "new".into() }]);
    for (target, shown) in [("gone", "new"), ("other", "other")] {
        let calls = |id| edge("gone", id, EdgeKind::Calls, Some(7));
        assert_eq!(shadow.shown_edge(calls(target)), calls(shown));
    }
}
