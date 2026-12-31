// codechi:test zut
use super::ErrorCode;

#[test]
fn carries_the_standard_json_rpc_codes() {
    assert_eq!(ErrorCode::ParseError as i64, -32700);
    assert_eq!(ErrorCode::InvalidRequest as i64, -32600);
    assert_eq!(ErrorCode::MethodNotFound as i64, -32601);
    assert_eq!(ErrorCode::InvalidParams as i64, -32602);
    assert_eq!(ErrorCode::InternalError as i64, -32603);
    assert_eq!(ErrorCode::ServerDraining as i64, -32000);
}
