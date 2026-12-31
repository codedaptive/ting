// codechi:test zut
use super::mark_edge::mark_edge;
use ::shared::EdgeKind;
use serde_json::json;

/// The doubles next to 0.8 pin the cutoff to one ulp; strictness at 0.8 itself is the 0.8 row of `mark_edge_tests`' `edges_are_marked_by_the_suspects_tests`.
#[test]
fn the_cutoff_is_0_8_to_one_ulp() {
    let just_below = f64::from_bits(0.8f64.to_bits() - 1);
    let just_above = f64::from_bits(0.8f64.to_bits() + 1);
    // (confidence, low confidence)
    let cases = [(just_below, true), (just_above, false)];
    for (confidence, low_confidence) in cases {
        let metadata = json!({"resolvedBy": "import", "confidence": confidence});
        let marks = mark_edge(EdgeKind::Calls, metadata.as_object(), Some("a.ts"), Some("b.ts"));
        assert_eq!(marks.low_confidence, low_confidence, "{confidence:?}");
    }
}
