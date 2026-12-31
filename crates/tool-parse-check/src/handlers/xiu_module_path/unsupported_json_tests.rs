// codechi:test zut
use super::unsupported_json;
use serde_json::{json, Value};

#[test]
fn zut_unsupported_json() {
    let rows: [(&str, Value); 2] = [
        ("go", json!({"unsupported": "not supported for go yet"})),
        ("javascript", json!({"unsupported": "not supported for javascript yet"})),
    ];
    for (language, expected) in rows {
        assert_eq!(unsupported_json(language), expected, "{language}");
    }
}
