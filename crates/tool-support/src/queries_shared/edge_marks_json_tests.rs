// codechi:test zit
use super::edge_marks::EdgeMarks;
use super::edge_marks_json::edge_marks_json;
use serde_json::Value;

#[test]
fn marked_edges_carry_confidence_and_name_only() {
    let marks = |name_only, low_confidence, confidence| EdgeMarks {
        name_only,
        low_confidence,
        confidence,
    };
    let cases = [
        (marks(false, false, 1.0), None),
        (
            marks(true, false, 1.0),
            Some(r#"{"confidence":1,"nameOnly":true}"#),
        ),
        (
            marks(false, true, 0.7),
            Some(r#"{"confidence":0.7,"nameOnly":false}"#),
        ),
        (
            marks(true, false, f64::NAN),
            Some(r#"{"confidence":null,"nameOnly":true}"#),
        ),
    ];
    for (marks, expected) in cases {
        let text = edge_marks_json(&marks).map(|fields| Value::Object(fields).to_string());
        assert_eq!(text.as_deref(), expected, "{marks:?}");
    }
}
