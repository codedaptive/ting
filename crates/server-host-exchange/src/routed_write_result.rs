//! What one machine-server `ccting/indexWrite` reply's `result` carries for an init, index or uninit.

use super::ControlFailure;
use serde_json::{Value, json};
use index_data::SyncResult;

/// The builder's answer inside one `indexWrite` reply's `result`: `routed: true` with a `result` is that value;
/// `routed: false` is `Failed` with its `reason`; anything else is `Failed` naming the reply as `what`'s.
pub fn routed_write_result(mut result: Value, what: &str) -> Result<Value, ControlFailure> {
    if result["routed"] == json!(false) {
        return Err(ControlFailure::Failed(result["reason"].as_str().unwrap_or_default().to_string()));
    }
    let routed = result["routed"] == json!(true);
    result.get_mut("result").filter(|_| routed).map(Value::take)
        .ok_or_else(|| ControlFailure::Failed(format!("the Ting server's {what} reply is not routed")))
}

/// The failure when the server routed the sync but its `sync` is missing or is not a `SyncResult`.
const NOT_AN_ANSWER: &str = "the Ting server's sync reply is not a sync answer";

/// What one sync reply's `result` means: `routed: true` with a `sync` that is a `SyncResult` is that answer;
/// `routed: false` is `Failed` with its `reason`; anything else is `Failed(NOT_AN_ANSWER)`.
pub fn sync_reply_answer(mut result: Value) -> Result<SyncResult, ControlFailure> {
    if result["routed"] == json!(false) {
        return Err(ControlFailure::Failed(result["reason"].as_str().unwrap_or_default().to_string()));
    }
    let routed = result["routed"] == json!(true);
    let sync = result.get_mut("result").and_then(|inner| inner.get_mut("sync")).filter(|_| routed).map(Value::take);
    sync.and_then(|sync| serde_json::from_value(sync).ok())
        .ok_or_else(|| ControlFailure::Failed(NOT_AN_ANSWER.to_string()))
}
