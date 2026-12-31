// codechi:test zut
use super::*;
#[test]
fn numbers_and_nulls() {
    assert_eq!(diagnostic_value_float(&serde_json::json!(2.5)), 2.5);
    assert_eq!(diagnostic_value_float(&serde_json::Value::Null), 0.0);
}
