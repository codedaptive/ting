//! `botlink call`.

use super::bot_frame::bot_frame;
use super::bot_reply_result::bot_reply_result;
use super::is_tool_error::is_tool_error;
use super::bot_exit::BotExit;
use super::bot_outcome::BotOutcome;
use super::bot_transport::BotTransport;
use serde_json::{json, Value};

/// One `tools/call` of `tool` with `arguments`; stdout is the tool's raw MCP result object (`content`, and
/// `isError` when set), never unwrapped, exit 2 when `isError` is true and 0 otherwise, as mootx01's botLink.
/// `tool` is the MCP tool name as registered (`explore`, `node`), sent as given.
/// `projectPath` is the server's to require: a call without it is answered by the server's call guard with
/// "missing argument: root path to the code you wish to query", success-shaped as for every client, and so
/// exit 0. A JSON-RPC error (an unknown tool) or a failed exchange is exit 1 (`bot_reply_result`).
pub fn bot_call(transport: &mut BotTransport, tool: &str, arguments: &Value) -> BotOutcome {
    let frame = bot_frame(
        1,
        "tools/call",
        json!({"name": tool, "arguments": arguments}),
    );
    match bot_reply_result((transport.send)(&frame, true), "tools/call") {
        Err(outcome) => outcome,
        Ok(result) => BotOutcome {
            exit: if is_tool_error(&result) {
                BotExit::ToolError
            } else {
                BotExit::Ok
            },
            stdout: Some(result),
        },
    }
}
