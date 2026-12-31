// codechi:test rit

use shared::{Edge, EdgeKind};

use super::merged_by_edge_key::merged_by_edge_key;
use super::shadowed_reads_fixture_tests::shadow;
use crate::database::test_store::edge;

fn marked(source: &str, target: &str, line: u32) -> Edge {
    Edge { metadata: Some(serde_json::Map::new()), ..edge(source, target, EdgeKind::Calls, Some(line)) }
}

fn calls(source: &str, target: &str, line: u32) -> Edge {
    edge(source, target, EdgeKind::Calls, Some(line))
}

#[test]
fn merges_base_and_overlay_rows_by_edge_key() {
    let mut shadow = shadow().with_pairs(vec![crate::NodePair { base_node_id: "gone".into(), layer_node_id: "new".into() }]);
    shadow.edge_overrides.insert(crate::EdgeKey::from(&calls("a", "gone", 3)));
    let cases = [
        ("hidden source or override", vec![calls("gone", "b", 1), calls("x", "y", 3)], vec![], vec![]),
        ("paired target", vec![calls("a", "gone", 2)], vec![], vec![calls("a", "new", 2)]),
        ("override below", vec![calls("a", "gone", 3)], vec![], vec![]),
        ("shown key", vec![marked("a", "gone", 2)], vec![calls("a", "new", 2)], vec![marked("a", "new", 2)]),
        ("a key both layers hold answers once, as the base's", vec![marked("a", "b", 1)], vec![calls("a", "b", 1)], vec![marked("a", "b", 1)]),
        ("an overlay row whose base key is overridden answers", vec![marked("x", "y", 3)], vec![calls("x", "y", 3)], vec![calls("x", "y", 3)]),
        (
            "each layer's order is kept",
            vec![calls("c", "d", 9), calls("a", "b", 2)],
            vec![calls("e", "f", 7), calls("b", "a", 1)],
            vec![calls("c", "d", 9), calls("a", "b", 2), calls("e", "f", 7), calls("b", "a", 1)],
        ),
    ];
    for (case, base, overlay, expected) in cases {
        assert_eq!(merged_by_edge_key(&shadow, base, overlay, |row| row), expected, "{case}");
    }
}
