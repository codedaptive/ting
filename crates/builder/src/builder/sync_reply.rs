use super::SyncAnswer;
use ::index::SyncResult;

pub(super) fn sync_reply(result: &SyncResult) -> serde_json::Value {
    serde_json::json!({
        "filesChanged": result.added.len() + result.modified.len() + result.removed.len(),
        "sync": SyncAnswer::from(result),
    })
}
