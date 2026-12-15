use cli_botlink_operations::{bot_frame, is_tool_error};
use serde_json::{json, Value};

#[test]
fn requests_are_one_compact_line_with_an_unsigned_id_and_verbatim_params() {
    let frame = bot_frame(u64::MAX, "tools/call", json!({"name": "a\nb"}));
    assert!(!frame.contains(['\n', '\r']));
    assert_eq!(serde_json::from_str::<Value>(&frame).unwrap(),
        json!({"jsonrpc": "2.0", "id": u64::MAX, "method": "tools/call", "params": {"name": "a\nb"}}));
    assert_eq!(serde_json::from_str::<Value>(&bot_frame(0, "", Value::Null)).unwrap(),
        json!({"jsonrpc": "2.0", "id": 0, "method": "", "params": null}));
}

#[test]
fn only_a_boolean_true_marks_a_tool_error() {
    assert!(is_tool_error(&json!({"isError": true})));
    for value in [json!({}), json!(null), json!({"isError": false}), json!({"isError": "true"}), json!({"isError": 1})] {
        assert!(!is_tool_error(&value));
    }
}
