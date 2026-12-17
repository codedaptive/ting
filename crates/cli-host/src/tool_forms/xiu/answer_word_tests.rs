// codechi:test zut
use super::answer_word::answer_word;
use serde_json::json;

#[test]
fn zut_answer_word() {
    let rows = [
        (json!({"kind": "function"}), "function"),
        (json!({"kind": ""}), ""),
        (json!({}), ""),
        (json!({"kind": null}), ""),
        (json!({"kind": 7}), ""),
    ];
    for (object, want) in rows {
        assert_eq!(answer_word(&object, "kind"), want, "{object}");
    }
}
