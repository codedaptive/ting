// codechi:test rit
use super::Session;
use ::server_core::protocol::ToolRegistry;
use serde_json::{json, Value};

#[test]
fn a_request_that_sends_no_notification_hands_the_sink_nothing_and_replies_as_handle_line() {
    let rows = [
        ("ping", r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#, Some(json!({"jsonrpc":"2.0","id":1,"result":{}}))),
        ("not JSON", "{not json", Some(json!({"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"Parse error: invalid JSON"}}))),
        ("a notification", r#"{"jsonrpc":"2.0","method":"initialized"}"#, None),
    ];
    let session = Session::new(None, &[], ToolRegistry::new());
    for (case, line, expected) in rows {
        let mut events = Vec::new();
        let reply = session.handle_line_with_events(line, &mut |event| events.push(event.to_string()));
        assert!(events.is_empty(), "{case}: {events:?}");
        assert_eq!(reply.map(|r| serde_json::from_str::<Value>(&r).unwrap()), expected, "{case}");
    }
}
