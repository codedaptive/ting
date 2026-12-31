// codechi:test rit
//! Longer than its one-call code: the case spells out both layers' rows and the merged answer.

use shared::EdgeKind;

use super::merged_edges::merged_edges;
use super::shadowed_reads_fixture_tests::shadow;
use crate::database::test_store::edge;

/// The merge rule itself is `merged_by_edge_key_tests`; this checks `merged_edges` applies it to plain edges.
#[test]
fn drops_hidden_base_edges_and_keeps_both_layers_in_order() {
    let base = vec![
        edge("x", "y", EdgeKind::Calls, Some(3)),
        edge("gone", "b", EdgeKind::Calls, Some(2)),
        edge("b", "a", EdgeKind::Calls, Some(1)),
    ];
    let overlay = vec![edge("n", "a", EdgeKind::Calls, Some(4)), edge("b", "a", EdgeKind::Calls, Some(1))];
    let merged = merged_edges(&shadow(), base, overlay);
    assert_eq!(merged, [edge("b", "a", EdgeKind::Calls, Some(1)), edge("n", "a", EdgeKind::Calls, Some(4))]);
}
