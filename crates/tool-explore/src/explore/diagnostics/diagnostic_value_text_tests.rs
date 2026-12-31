// codechi:test zut
use super::*;
#[test]
fn strings_and_nulls() {
    assert_eq!(diagnostic_value_text(&serde_json::json!("a")), "a");
    assert_eq!(diagnostic_value_text(&serde_json::Value::Null), "");
}
