// codechi:test rit
use shared::EdgeKind;

use super::merged_edges_with_ids::merged_edges_with_ids;
use super::shadowed_reads_fixture_tests::shadow;
use crate::database::test_store::edge;

/// The merge rule itself is `merged_by_edge_key_tests`; this checks the ids: a base id is kept, an overlay row whose
/// key the base shows is dropped though its id differs, and an overlay id is encoded at the overlay's depth.
#[test]
fn keeps_visible_base_ids_and_encodes_overlay_ids_of_keys_the_base_does_not_show() {
    let base = vec![(3, edge("b", "a", EdgeKind::Calls, Some(3)))];
    let overlay = vec![(1, edge("b", "a", EdgeKind::Calls, Some(3))), (2, edge("n", "a", EdgeKind::Calls, Some(4)))];
    // Depth 1: an overlay row's id is (1 << 40) | local.
    let expected = vec![(3, edge("b", "a", EdgeKind::Calls, Some(3))), (1_099_511_627_778, edge("n", "a", EdgeKind::Calls, Some(4)))];
    assert_eq!(merged_edges_with_ids(&shadow(), 1, base, overlay), expected);
}
