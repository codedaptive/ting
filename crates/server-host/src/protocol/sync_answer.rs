use super::builder_write_answer::builder_write_answer;
use crate::builder::sync_files_changed;
use ::builder::SyncAnswer;
use ::server_core::protocol::{ErrorCode, QueuePlace};
use ::watch_sync::WatchSyncError;
use serde_json::{json, Value};

pub(super) fn sync_answer(
    outcome: Option<Result<Option<SyncAnswer>, WatchSyncError>>,
    held_by: &dyn Fn() -> String,
    queue_place: &dyn Fn() -> Option<QueuePlace>,
) -> Result<Value, (ErrorCode, String, Option<&'static str>)> {
    match outcome {
        Some(Ok(Some(sync))) => Ok(json!({"routed": true, "result": {
            "filesChanged": sync_files_changed(&sync),
            "sync": sync,
        }})),
        Some(Ok(None)) => Err((ErrorCode::InternalError, held_by(), Some("LockUnavailableError"))),
        other => builder_write_answer(other, queue_place),
    }
}
