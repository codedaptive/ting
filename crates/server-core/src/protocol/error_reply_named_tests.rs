// codechi:test zit
use super::{error_reply_named, ErrorCode};
use serde_json::json;

#[test]
fn zut_named_error_includes_error_name_in_data() {
    assert_eq!(
        error_reply_named(json!(7), ErrorCode::InternalError, "held", "LockUnavailableError"),
        json!({"jsonrpc":"2.0","id":7,"error":{"code":-32603,"message":"held","data":{"errorName":"LockUnavailableError"}}})
    );
}
