// codechi:test zut
use super::*;
#[test]
fn integers_and_nulls() {
    assert_eq!(diagnostic_value_integer(&serde_json::json!(1234)), "1,234");
    assert_eq!(diagnostic_value_integer(&serde_json::Value::Null), "0");
}
