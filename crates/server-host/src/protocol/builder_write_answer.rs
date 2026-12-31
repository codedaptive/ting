use super::building_write_reply::building_write_reply;
use ::server_core::protocol::{ErrorCode, QueuePlace, QueuedPlace};
use ::watch_sync::WatchSyncError;
use serde_json::{json, Value};

pub(super) fn builder_write_answer<T: serde::Serialize>(
    outcome: Option<Result<T, WatchSyncError>>,
    queue_place: &dyn Fn() -> Option<QueuePlace>,
) -> Result<Value, (ErrorCode, String, Option<&'static str>)> {
    match outcome {
        None => Ok(json!({"routed": false, "reason": "the index builder is not running"})),
        Some(Ok(value)) => Ok(json!({"routed": true, "result": value})),
        Some(Err(WatchSyncError::LockUnavailable(message))) => {
            Err((ErrorCode::InternalError, message, Some("LockUnavailableError")))
        }
        Some(Err(WatchSyncError::Failed(message))) => Err((ErrorCode::InternalError, message, Some("Error"))),
        Some(Err(WatchSyncError::NotHeld(message))) => Ok(match queue_place() {
            Some(QueuePlace::Queued { jobs_ahead, cold_builds_ahead }) => {
                building_write_reply(Some(QueuedPlace { jobs_ahead, cold_builds_ahead }))
            }
            Some(QueuePlace::Running) => building_write_reply(None),
            Some(QueuePlace::NotQueued | QueuePlace::OlderFormat) | None => json!({"routed": false, "reason": message}),
        }),
    }
}
