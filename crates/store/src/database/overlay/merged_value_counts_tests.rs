// codechi:test rit
use shared::NodeKind;

use super::merged_value_counts::merged_value_counts;

#[test]
fn base_less_removed_plus_overlay_in_value_order() {
    let values = [NodeKind::Class, NodeKind::Function, NodeKind::Method];
    let merged = merged_value_counts(
        &values,
        vec![(NodeKind::Function, 3), (NodeKind::Class, 1)],
        [NodeKind::Function, NodeKind::Class],
        vec![(NodeKind::Method, 2), (NodeKind::Function, 1)],
    );
    assert_eq!(merged, [(NodeKind::Function, 3), (NodeKind::Method, 2)]);
}

#[test]
fn a_value_removed_to_zero_is_left_out() {
    let values = [NodeKind::Function];
    let merged = merged_value_counts(&values, vec![(NodeKind::Function, 1)], [NodeKind::Function], Vec::new());
    assert!(merged.is_empty());
}
