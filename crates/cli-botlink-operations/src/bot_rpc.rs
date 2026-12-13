//! `botlink rpc`.

use super::bot_failure::bot_failure;
use super::is_tool_error::is_tool_error;
use super::bot_exit::BotExit;
use super::bot_outcome::BotOutcome;
use super::bot_transport::BotTransport;
use serde_json::Value;

/// Sends the caller's JSON-RPC `frame` (a JSON object, checked by `read_rpc_frame`) as the connection's one
/// frame and prints the server's reply frame whole, as mootx01's botLink `rpc`. The frame goes as one compact
/// line, since the server reads one message per line; its keys and values are kept. No reply (a
/// notification, or anything else the server does not answer) is empty stdout, exit 0. A reply with a
/// JSON-RPC `error` is exit 1 and one whose `result` has `isError: true` exit 2, the reply frame printed
/// either way (not the `{"ok":false}` shape: the frame already carries the protocol's error); otherwise 0. A
/// failed exchange is `{"ok":false,...}`, exit 1.
pub fn bot_rpc(transport: &mut BotTransport, frame: &Value) -> BotOutcome {
    match (transport.send)(&frame.to_string(), true) {
        Err(e) => bot_failure(BotExit::Transport, &e),
        Ok(None) => BotOutcome {
            stdout: None,
            exit: BotExit::Ok,
        },
        Ok(Some(reply)) => {
            let exit = if reply.get("error").is_some() {
                BotExit::Transport
            } else if reply.get("result").is_some_and(is_tool_error) {
                BotExit::ToolError
            } else {
                BotExit::Ok
            };
            BotOutcome {
                stdout: Some(reply),
                exit,
            }
        }
    }
}
