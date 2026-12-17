// codechi:test zut
use super::mark_edge::mark_edge;
use ::shared::EdgeKind;
use serde_json::{json, Value};

/// `mark_edge`'s doc: a NaN confidence is not low; an unreadable confidence is NaN (`edge_confidence`'s doc). How values coerce is
/// `edge_confidence_tests`; the readable confidences' marks are `mark_edge_tests`.
#[test]
fn an_unreadable_confidence_is_nan_and_not_low() {
    // (recorded confidence, low confidence)
    let cases: Vec<(Value, bool)> = vec![(json!("high"), false)];
    for (recorded, low_confidence) in cases {
        let metadata = json!({"resolvedBy": "import", "confidence": recorded});
        let marks = mark_edge(EdgeKind::Calls, metadata.as_object(), Some("a.ts"), Some("b.ts"));
        assert_eq!(marks.low_confidence, low_confidence, "{recorded}");
        assert!(marks.confidence.is_nan(), "{recorded}: got {}", marks.confidence);
    }
}
