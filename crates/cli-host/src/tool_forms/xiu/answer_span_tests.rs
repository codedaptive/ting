// codechi:test zut
use super::answer_span::answer_span;
use serde_json::json;

#[test]
fn zut_answer_span() {
    let rows = [
        (json!({"start_line": 3, "end_line": 9}), Some("3-9")),
        (json!({"start_line": 0, "end_line": 0}), Some("0-0")),
        (json!({"start_line": 3}), None),
        (json!({"end_line": 9}), None),
        (json!({"start_line": "3", "end_line": 9}), None),
        (json!({"start_line": -1, "end_line": 9}), None),
    ];
    for (object, want) in rows {
        assert_eq!(answer_span(&object, "start_line", "end_line").as_deref(), want, "{object}");
    }
}
