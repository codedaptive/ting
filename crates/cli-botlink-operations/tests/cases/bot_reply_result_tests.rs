use cli_botlink_operations::{bot_failure, bot_reply_result, BotExit};
use serde_json::json;

#[test]
fn failures_end_the_operation_with_exit_1() {
    let failed = |reply, want: &str| {
        assert_eq!(
            bot_reply_result(reply, "tools/call"),
            Err(bot_failure(BotExit::Transport, want))
        );
    };
    failed(Err("down".into()), "down");
    failed(Ok(None), "no response received");
    failed(
        Ok(Some(
            json!({"error": {"code": -32602, "message": "Unknown tool: x"}}),
        )),
        r#"tool error: {"code":-32602,"message":"Unknown tool: x"}"#,
    );
    failed(
        Ok(Some(json!({"result": []}))),
        "no result field in tools/call response",
    );
}
