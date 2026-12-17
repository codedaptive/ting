// codechi:test zut
use super::is_tool_error;
use serde_json::json;

#[test]
fn only_is_error_true_is_an_error() {
    assert!(is_tool_error(&json!({"content": [], "isError": true})));
    assert!(!is_tool_error(&json!({"content": [], "isError": false})));
    assert!(!is_tool_error(&json!({"content": []})));
    assert!(!is_tool_error(&json!({"isError": "true"})));
}
