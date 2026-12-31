// codechi:test zit
use super::test_transport::canned;
use super::{bot_call, bot_failure, BotExit};
use serde_json::json;

#[test]
fn the_tool_is_called_by_the_name_given_and_its_raw_result_printed() {
    let result = json!({"content": [{"type": "text", "text": "hi"}]});
    let (mut transport, sent) = canned(vec![Ok(Some(json!({"id": 1, "result": result})))]);
    let outcome = bot_call(&mut transport, "explore", &json!({"projectPath": "/r"}));
    assert_eq!(outcome.exit, BotExit::Ok);
    assert_eq!(outcome.stdout, Some(result));
    assert_eq!(
        sent.borrow()[0],
        (
            json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "explore", "arguments": {"projectPath": "/r"}}}),
            true
        )
    );
}

#[test]
fn is_error_true_is_exit_2_with_the_result() {
    let result = json!({"content": [{"type": "text", "text": "no"}], "isError": true});
    let (mut transport, _) = canned(vec![Ok(Some(json!({"result": result})))]);
    let outcome = bot_call(&mut transport, "node", &json!({}));
    assert_eq!(outcome.exit, BotExit::ToolError);
    assert_eq!(outcome.stdout, Some(result));
}

#[test]
fn a_json_rpc_error_is_exit_1() {
    let error = json!({"code": -32602, "message": "Unknown tool: x"});
    let (mut transport, _) = canned(vec![Ok(Some(json!({"error": error})))]);
    assert_eq!(
        bot_call(&mut transport, "x", &json!({})),
        bot_failure(BotExit::Transport, &format!("tool error: {error}"))
    );
}
