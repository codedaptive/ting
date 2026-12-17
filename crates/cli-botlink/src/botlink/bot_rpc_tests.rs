// codechi:test zit
use super::test_transport::canned;
use super::{bot_failure, bot_rpc, BotExit, BotOutcome};
use serde_json::json;

#[test]
fn the_frame_is_sent_last_and_the_reply_printed_whole() {
    let frame = json!({"jsonrpc": "2.0", "id": "abc", "method": "tools/list"});
    let reply = json!({"jsonrpc": "2.0", "id": "abc", "result": {"tools": []}});
    let (mut transport, sent) = canned(vec![Ok(Some(reply.clone()))]);
    assert_eq!(
        bot_rpc(&mut transport, &frame),
        BotOutcome {
            stdout: Some(reply),
            exit: BotExit::Ok
        }
    );
    assert_eq!(sent.borrow()[0], (frame, true));
}

#[test]
fn no_reply_is_empty_stdout_exit_0() {
    let (mut transport, _) = canned(vec![Ok(None)]);
    let note = json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
    assert_eq!(
        bot_rpc(&mut transport, &note),
        BotOutcome {
            stdout: None,
            exit: BotExit::Ok
        }
    );
}

#[test]
fn an_error_member_is_exit_1_and_is_error_exit_2_with_the_frame() {
    let frame = json!({"jsonrpc": "2.0", "id": 1, "method": "x"});
    let error = json!({"jsonrpc": "2.0", "id": 1, "error": {"code": -32601, "message": "Method not found: x"}});
    let (mut transport, _) = canned(vec![Ok(Some(error.clone()))]);
    let outcome = bot_rpc(&mut transport, &frame);
    assert_eq!(
        (outcome.stdout, outcome.exit),
        (Some(error), BotExit::Transport)
    );

    let failed = json!({"id": 1, "result": {"content": [], "isError": true}});
    let (mut transport, _) = canned(vec![Ok(Some(failed.clone()))]);
    let outcome = bot_rpc(&mut transport, &frame);
    assert_eq!(
        (outcome.stdout, outcome.exit),
        (Some(failed), BotExit::ToolError)
    );

    let (mut transport, _) = canned(vec![Err("gone".into())]);
    assert_eq!(
        bot_rpc(&mut transport, &frame),
        bot_failure(BotExit::Transport, "gone")
    );
}
