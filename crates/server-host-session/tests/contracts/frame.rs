use super::fixture::engine;
use ::server_core_tools::protocol::ToolRegistry;
use server_host_session::protocol::frame_awaits_reply;
use server_host_session::protocol::Session;
use std::sync::Arc;

/// Each row is checked twice: against its expected answer, and against whether a real `Session::handle_line`
/// writes a reply for the same frame.
#[test]
fn a_frame_awaits_a_reply_exactly_when_the_machine_server_writes_one() {
    let rows = [
        ("blank", "", false),
        ("whitespace only", " \t ", false),
        ("not json", "{oops", true),
        ("array", "[]", true),
        ("object without jsonrpc", r#"{"id":1,"method":"ping"}"#, true),
        ("v2 without method or id", r#"{"jsonrpc":"2.0"}"#, true),
        ("v2 response with result", r#"{"jsonrpc":"2.0","id":1,"result":{}}"#, false),
        ("v2 response with error", r#"{"jsonrpc":"2.0","id":1,"error":{"code":-1,"message":"x"}}"#, false),
        ("v2 request with id", r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#, true),
        ("v2 request with id null", r#"{"jsonrpc":"2.0","id":null,"method":"ping"}"#, true),
        ("v2 unknown method with id", r#"{"jsonrpc":"2.0","id":2,"method":"no/such"}"#, true),
        ("v2 notification", r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#, false),
        ("v2 initialized sent with an id", r#"{"jsonrpc":"2.0","id":1,"method":"initialized"}"#, false),
    ];
    let session = Session::shared(None, &[], Arc::new(engine(ToolRegistry::new())));
    let wrong: Vec<&str> = rows
        .iter()
        .filter(|(_, frame, expected)| frame_awaits_reply(frame) != *expected)
        .map(|(name, _, _)| *name)
        .collect();
    assert!(wrong.is_empty(), "rows answered wrongly: {wrong:?}");
    let unlike_the_session: Vec<&str> = rows
        .iter()
        .filter(|(_, frame, _)| frame_awaits_reply(frame) != session.handle_line(frame).is_some())
        .map(|(name, _, _)| *name)
        .collect();
    assert!(unlike_the_session.is_empty(), "rows the session answers otherwise: {unlike_the_session:?}");
}
