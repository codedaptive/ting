// codechi:test rit
//! Longer than its code: each of the rule's four cases spells out both layers' rows and the merged answer.

use shared::{Edge, EdgeKind};

use super::merged_by_edge_key::merged_by_edge_key;
use super::shadowed_reads_fixture_tests::shadow;
use crate::database::test_store::edge;

/// A call edge `source -> target` at `line`, marked by metadata so a row from one layer is told from the same key's
/// row from the other.
fn marked(source: &str, target: &str, line: u32) -> Edge {
    Edge { metadata: Some(serde_json::Map::new()), ..edge(source, target, EdgeKind::Calls, Some(line)) }
}

fn calls(source: &str, target: &str, line: u32) -> Edge {
    edge(source, target, EdgeKind::Calls, Some(line))
}

/// The fixture `shadow` hides node `gone` and overrides the key `x -> y` calls at line 3.
#[test]
fn merges_base_and_overlay_rows_by_edge_key() {
    let cases: [(&str, Vec<Edge>, Vec<Edge>, Vec<Edge>); 4] = [
        ("a hidden base row is dropped", vec![calls("gone", "b", 1), calls("a", "gone", 2), calls("x", "y", 3)], vec![], vec![]),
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
        assert_eq!(merged_by_edge_key(&shadow(), base, overlay, |row| row), expected, "{case}");
    }
}
