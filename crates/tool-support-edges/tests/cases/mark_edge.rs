use serde_json::{json, Value};
use shared_model::EdgeKind;
use tool_support_edges::mark_edge;

#[test]
fn edges_are_marked_by_the_suspects_tests() {
    let unreadable = json!({"confidence":"unrated"});
    let marks = mark_edge(EdgeKind::Calls, unreadable.as_object(), None, None);
    assert!(marks.confidence.is_nan() && !marks.low_confidence);
    // (kind, metadata, source file, target file, name only, low confidence, confidence)
    let cases: Vec<(EdgeKind, Value, &str, &str, bool, bool, f64)> = vec![
        (EdgeKind::Calls, json!({"resolvedBy": "fuzzy", "confidence": 0.5}), "a.ts", "b.ts", true, true, 0.5),
        (EdgeKind::Calls, json!({"resolvedBy": "exact-match"}), "a.ts", "b.ts", true, false, 1.0),
        (EdgeKind::Calls, json!({"resolvedBy": "exact-match"}), "a.ts", "a.ts", false, false, 1.0),
        (
            EdgeKind::Calls,
            json!({"resolvedBy": "instance-method", "confidence": 0.7}),
            "a.ts",
            "b.ts",
            true,
            true,
            0.7,
        ),
        (
            EdgeKind::Calls,
            json!({"resolvedBy": "instance-method", "confidence": 0.95}),
            "a.ts",
            "b.ts",
            false,
            false,
            0.95,
        ),
        (
            EdgeKind::References,
            json!({"resolvedBy": "fuzzy", "confidence": 0.6}),
            "a.ts",
            "b.ts",
            false,
            true,
            0.6,
        ),
        (
            EdgeKind::Calls,
            json!({"resolvedBy": "import", "confidence": 0.79999}),
            "a.ts",
            "b.ts",
            false,
            true,
            0.79999,
        ),
        (EdgeKind::Calls, json!({"resolvedBy": "import", "confidence": 0.8}), "a.ts", "b.ts", false, false, 0.8),
        (EdgeKind::Calls, json!({"resolvedBy": "import", "confidence": "0.5"}), "a.ts", "b.ts", false, true, 0.5),
        (EdgeKind::Calls, json!({"resolvedBy": "import", "confidence": true}), "a.ts", "b.ts", false, false, 1.0),
        (EdgeKind::Calls, json!({"resolvedBy": "import", "confidence": false}), "a.ts", "b.ts", false, true, 0.0),
        (EdgeKind::Calls, Value::Null, "a.ts", "b.ts", false, false, 1.0),
    ];
    for (kind, metadata, source, target, name_only, low_confidence, confidence) in cases {
        let marks = mark_edge(kind, metadata.as_object(), Some(source), Some(target));
        assert_eq!(
            (marks.name_only, marks.low_confidence, marks.confidence),
            (name_only, low_confidence, confidence),
            "{kind:?} {metadata}"
        );
    }
}
