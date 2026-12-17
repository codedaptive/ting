// codechi:test zut
use super::payload_text::payload_text;
use serde_json::json;

#[test]
fn zut_falsy_and_missing_values_become_empty() {
    assert_eq!(payload_text(None), "");
    for value in [json!(null), json!(false), json!(0), json!(""), json!(0.0)] {
        assert_eq!(payload_text(Some(&value)), "", "{value}");
    }
}

#[test]
fn zut_truthy_scalars_use_javascript_string_conversion() {
    for (value, expected) in [(json!(true), "true"), (json!(42), "42"), (json!(-2.5), "-2.5"), (json!("hello"), "hello")] {
        assert_eq!(payload_text(Some(&value)), expected);
    }
}

#[test]
fn zut_object_and_array_use_javascript_string_conversion() {
    assert_eq!(payload_text(Some(&json!({"a": 1}))), "[object Object]");
    assert_eq!(payload_text(Some(&json!([1, null, false, "x", [2, 3], {"x": 1}]))), "1,,false,x,2,3,[object Object]");
    assert_eq!(payload_text(Some(&json!([]))), "");
}
