//! `botlink list`.

use super::bot_failure::bot_failure;
use super::bot_frame::bot_frame;
use super::bot_reply_result::bot_reply_result;
use super::bot_exit::BotExit;
use super::bot_outcome::BotOutcome;
use super::bot_transport::BotTransport;
use serde_json::{json, Value};

/// The most `tools/list` pages followed: a server that hands out cursors forever must not hang a one-shot
/// process, and 64 pages is far beyond any real tool list (Ting's server sends one page).
const MAX_LIST_PAGES: u64 = 64;

/// The server's `tools/list` result object, `{"tools":[...]}`, as the server lists it to this session (its
/// tool allowlist applied), exit 0. As mootx01's botLink: a `nextCursor` is followed here and every page's
/// tools printed as one array, so the caller never pages; an absent or empty cursor ends it. A failed page
/// ends the operation (`bot_reply_result`), as does a list longer than 64 pages.
pub fn bot_list(transport: &mut BotTransport) -> BotOutcome {
    let mut tools: Vec<Value> = Vec::new();
    let mut cursor: Option<String> = None;
    for id in 1..=MAX_LIST_PAGES {
        let params = match &cursor {
            Some(cursor) => json!({"cursor": cursor}),
            None => json!({}),
        };
        let frame = bot_frame(id, "tools/list", params);
        let result = match bot_reply_result((transport.send)(&frame, false), "tools/list") {
            Ok(result) => result,
            Err(outcome) => return outcome,
        };
        if let Some(page) = result.get("tools").and_then(Value::as_array) {
            tools.extend(page.iter().cloned());
        }
        match result.get("nextCursor").and_then(Value::as_str) {
            Some(next) if !next.is_empty() => cursor = Some(next.to_string()),
            _ => {
                return BotOutcome {
                    stdout: Some(json!({"tools": tools})),
                    exit: BotExit::Ok,
                }
            }
        }
    }
    bot_failure(
        BotExit::Transport,
        &format!("tools/list did not terminate within {MAX_LIST_PAGES} pages"),
    )
}
