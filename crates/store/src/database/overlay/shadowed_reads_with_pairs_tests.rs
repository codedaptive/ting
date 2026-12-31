use std::collections::HashMap;

use super::shadowed_reads_fixture_tests::shadow;
use crate::NodePair;

#[test]
fn pairs_only_path_hidden_nodes_in_both_directions() {
    let shadow = shadow().with_pairs(vec![
        NodePair { base_node_id: "gone".into(), layer_node_id: "new".into() },
        NodePair { base_node_id: "moved".into(), layer_node_id: "other".into() },
    ]);
    assert_eq!(shadow.layer_by_base, HashMap::from([("gone".into(), "new".into())]));
    assert_eq!(shadow.base_by_layer, HashMap::from([("new".into(), "gone".into())]));
}
