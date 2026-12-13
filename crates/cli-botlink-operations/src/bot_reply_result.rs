//! The `result` of the reply to a request botLink built.

use super::bot_failure::bot_failure;
use super::bot_exit::BotExit;
use super::bot_outcome::BotOutcome;
use serde_json::Value;

/// The `result` object of `reply`, the server's answer to a `method` request botLink built, or the outcome
/// that ends the operation with exit 1, as mootx01's botLink: a failed exchange, no reply, a JSON-RPC
/// `error` (`tool error: <error>`), or a reply without a `result` object.
pub fn bot_reply_result(
    reply: Result<Option<Value>, String>,
    method: &str,
) -> Result<Value, BotOutcome> {
    let reply = match reply {
        Err(e) => return Err(bot_failure(BotExit::Transport, &e)),
        Ok(None) => return Err(bot_failure(BotExit::Transport, "no response received")),
        Ok(Some(reply)) => reply,
    };
    if let Some(error) = reply.get("error") {
        return Err(bot_failure(
            BotExit::Transport,
            &format!("tool error: {error}"),
        ));
    }
    match reply.get("result") {
        Some(result) if result.is_object() => Ok(result.clone()),
        _ => Err(bot_failure(
            BotExit::Transport,
            &format!("no result field in {method} response"),
        )),
    }
}
