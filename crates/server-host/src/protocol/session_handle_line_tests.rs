// codechi:test rit
use ::server_core::protocol::fake_tool::echo;
use super::Session;
use ::server_core::protocol::ToolRegistry;
use serde_json::{json, Value};

fn session() -> Session {
    let mut registry = ToolRegistry::new();
    registry.register(echo("explore"));
    Session::new(None, &[], registry)
}

fn reply(session: &Session, line: &str) -> Value {
    serde_json::from_str(&session.handle_line(line).expect("a reply")).expect("JSON reply")
}

#[test]
fn a_blank_line_is_ignored() {
    let s = session();
    assert_eq!(s.handle_line(""), None);
    assert_eq!(s.handle_line("   \t"), None);
}

#[test]
fn invalid_json_is_a_parse_error_with_a_null_id() {
    assert_eq!(
        reply(&session(), "{not json"),
        json!({"jsonrpc": "2.0", "id": null, "error": {"code": -32700, "message": "Parse error: invalid JSON"}})
    );
}

#[test]
fn a_message_that_is_not_json_rpc_2_is_an_invalid_request() {
    let invalid = json!({"jsonrpc": "2.0", "id": null, "error": {"code": -32600, "message": "Invalid Request: not a valid JSON-RPC 2.0 message"}});
    for line in [
        "[1,2]",
        "42",
        r#"{"jsonrpc":"1.0","id":1,"method":"ping"}"#,
        r#"{"id":1,"method":"ping"}"#,
        r#"{"jsonrpc":"2.0","id":1,"method":7}"#,
        r#"{"jsonrpc":"2.0","id":1}"#,
    ] {
        assert_eq!(reply(&session(), line), invalid, "{line}");
    }
}

#[test]
fn a_response_from_the_client_is_not_answered() {
    let s = session();
    assert_eq!(
        s.handle_line(r#"{"jsonrpc":"2.0","id":"cg-srv-1","result":{}}"#),
        None
    );
    assert_eq!(
        s.handle_line(r#"{"jsonrpc":"2.0","id":2,"error":{"code":1,"message":"x"}}"#),
        None
    );
}

#[test]
fn a_notification_is_never_answered() {
    let s = session();
    for method in [
        "initialized",
        "notifications/initialized",
        "ping",
        "tools/list",
        "no/such",
    ] {
        let line = json!({"jsonrpc": "2.0", "method": method}).to_string();
        assert_eq!(s.handle_line(&line), None, "{method}");
    }
}

#[test]
fn a_request_id_is_echoed_as_given() {
    let s = session();
    assert_eq!(
        reply(&s, r#"{"jsonrpc":"2.0","id":"abc","method":"ping"}"#)["id"],
        json!("abc")
    );
    assert_eq!(
        reply(&s, r#"{"jsonrpc":"2.0","id":0,"method":"ping"}"#)["id"],
        json!(0)
    );
    assert_eq!(
        reply(&s, r#"{"jsonrpc":"2.0","id":null,"method":"ping"}"#)["id"],
        Value::Null
    );
}

#[test]
fn the_reply_is_one_line() {
    let line = session()
        .handle_line(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#)
        .unwrap();
    assert!(!line.contains('\n'));
}
