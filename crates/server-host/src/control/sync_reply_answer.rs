use super::{ControlFailure, ProjectSyncReply};
use serde_json::{json, Value};

/// The failure when the server routed the sync but its `sync` is missing or is not a `SyncAnswer`.
const NOT_AN_ANSWER: &str = "the Ting server's sync reply is not a sync answer";

pub(super) fn sync_reply_answer(mut result: Value) -> Result<ProjectSyncReply, ControlFailure> {
    if result["routed"] == json!(false) {
        return Err(ControlFailure::Failed(result["reason"].as_str().unwrap_or_default().to_string()));
    }
    let routed = result["routed"] == json!(true);
    if routed && result["result"]["building"] == json!(true) {
        let queue_place = result["result"]["queuePlace"].as_u64().and_then(|place| u32::try_from(place).ok());
        return Ok(ProjectSyncReply::Building { queue_place });
    }
    let sync = result.get_mut("result").and_then(|inner| inner.get_mut("sync")).filter(|_| routed).map(Value::take);
    sync.and_then(|sync| serde_json::from_value(sync).ok())
        .map(ProjectSyncReply::Synced)
        .ok_or_else(|| ControlFailure::Failed(NOT_AN_ANSWER.to_string()))
}
