// codechi:test zit
use super::{error_reply, ErrorCode};
use serde_json::{json, Value};

#[test]
fn carries_the_code_and_message_and_no_data() {
    assert_eq!(
        error_reply(
            Value::Null,
            ErrorCode::ParseError,
            "Parse error: invalid JSON"
        ),
        json!({"jsonrpc": "2.0", "id": null, "error": {"code": -32700, "message": "Parse error: invalid JSON"}})
    );
    assert_eq!(
        error_reply(json!(3), ErrorCode::MethodNotFound, "Method not found: x"),
        json!({"jsonrpc": "2.0", "id": 3, "error": {"code": -32601, "message": "Method not found: x"}})
    );
}
