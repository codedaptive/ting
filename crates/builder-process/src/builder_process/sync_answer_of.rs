use ::builder::SyncAnswer;
use ::watch_sync::WatchSyncError;

pub(super) fn sync_answer_of(result: Option<serde_json::Value>) -> Result<Option<SyncAnswer>, WatchSyncError> {
    let not_a_sync = || WatchSyncError::Failed("the index builder's sync reply is not a sync result".into());
    let sync = result.as_ref().and_then(|result| result.get("sync")).ok_or_else(not_a_sync)?;
    serde_json::from_value(sync.clone()).map(Some).map_err(|_| not_a_sync())
}
