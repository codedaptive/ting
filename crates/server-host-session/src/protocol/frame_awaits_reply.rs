//! Whether the machine server answers a JSON-RPC frame.

use serde_json::Value;

/// True exactly when the machine server writes a reply line for `frame`, by the rules of `Session::handle_line`
/// and `Session::dispatch`. A blank line gets none. Text that is not JSON gets a parse error, and anything but an
/// object with `"jsonrpc":"2.0"` an invalid-request error. A 2.0 object with no string `method` gets none only
/// when it is a response (an `id` key and a `result` or `error` key), else an invalid-request error. A 2.0
/// object with a string `method` gets a reply when it has an `id` key, null included, except `initialized`,
/// which is never answered; without an `id` it is a notification and gets none. A client reads it where it
/// cannot wait for end of stream: botlink's `socket_exchange` on Windows, where the named pipe has no
/// half-close, returns at once for a last frame that gets no reply instead of reading.
pub fn frame_awaits_reply(frame: &str) -> bool {
    let trimmed = frame.trim();
    if trimmed.is_empty() {
        return false;
    }
    let Ok(Value::Object(message)) = serde_json::from_str::<Value>(trimmed) else {
        return true;
    };
    if message.get("jsonrpc").is_none_or(|v| v != "2.0") {
        return true;
    }
    let has_id = message.contains_key("id");
    match message.get("method").and_then(Value::as_str) {
        None => !(has_id && (message.contains_key("result") || message.contains_key("error"))),
        Some(method) => has_id && method != "initialized",
    }
}
