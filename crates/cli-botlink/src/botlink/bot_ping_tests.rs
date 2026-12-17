// codechi:test zit
use super::test_transport::canned;
use super::{bot_failure, bot_ping, BotExit};
use serde_json::json;

#[test]
fn ping_reports_the_transport_and_the_tool_count() {
    let (mut transport, _) = canned(vec![Ok(Some(
        json!({"result": {"tools": [{"name": "a"}, {"name": "b"}]}}),
    ))]);
    let outcome = bot_ping(&mut transport);
    assert_eq!(outcome.exit, BotExit::Ok);
    assert_eq!(
        outcome.stdout,
        Some(
            json!({"ok": true, "transport": "socket", "endpoint": "/tmp/s.sock", "toolCount": 2, "build": "9.9.9"})
        )
    );
}

#[test]
fn unknown_fields_are_left_out() {
    let (mut transport, _) = canned(vec![Ok(Some(json!({"result": {"tools": []}})))]);
    transport.endpoint = None;
    transport.build = None;
    assert_eq!(
        bot_ping(&mut transport).stdout,
        Some(json!({"ok": true, "transport": "socket", "toolCount": 0}))
    );
}

#[test]
fn a_dead_server_is_exit_1() {
    let (mut transport, _) = canned(vec![Err("no server".into())]);
    assert_eq!(
        bot_ping(&mut transport),
        bot_failure(BotExit::Transport, "no server")
    );
}
