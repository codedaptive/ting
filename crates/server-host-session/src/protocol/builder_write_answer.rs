//! `builder_write_answer`: the `ccting/indexWrite` answer for an `init`, `index` or `uninit` the builder did.

use ::server_core_wire::protocol::ErrorCode;
use ::watch_sync_errors::WatchSyncError;
use serde_json::{Value, json};
use crate::builder::sync_files_changed;
use index_data::{IndexProgress, SyncResult};

/// The `result` of a routed `init`, `index` or `uninit`, or the error to reply with (code, message, the
/// `errorName` for `data`), for what the builder answered:
/// - None (the builder cannot help, e.g. stopped): `{"routed": false, "reason": "the index builder is not
///   running"}`.
/// - `Ok(v)`: `{"routed": true, "result": v}`.
/// - `LockUnavailable(m)`: internal error `m` named `LockUnavailableError`.
/// - `Failed(m)`: internal error `m` named `Error`.
/// - `NotHeld(_)`: `{"routed": false, "reason": "the index builder does not hold the root"}`.
pub(super) fn builder_write_answer<T: serde::Serialize>(
    outcome: Option<Result<T, WatchSyncError>>,
) -> Result<Value, (ErrorCode, String, Option<&'static str>)> {
    match outcome {
        None => Ok(json!({"routed": false, "reason": "the index builder is not running"})),
        Some(Ok(value)) => Ok(json!({"routed": true, "result": value})),
        Some(Err(WatchSyncError::LockUnavailable(message))) => {
            Err((ErrorCode::InternalError, message, Some("LockUnavailableError")))
        }
        Some(Err(WatchSyncError::Failed(message))) => Err((ErrorCode::InternalError, message, Some("Error"))),
        Some(Err(WatchSyncError::NotHeld(_))) => {
            Ok(json!({"routed": false, "reason": "the index builder does not hold the root"}))
        }
    }
}

/// The `result` of a routed sync, or the error to reply with (code, message, the `errorName` for `data`), for
/// `ProjectBuilder::sync`'s answer. This is the one place that decides what a sync outcome means to the CLI;
/// `routed: false` and every error are failures the CLI exits 1 on, printed unless `--quiet`.
/// - None (the builder cannot help, e.g. stopped): `{"routed": false, "reason": "the index builder is not
///   running"}`.
/// - `Ok(Some(sync))`: `{"routed": true, "result": {"filesChanged": n, "sync": sync}}`, `n` the files the sync
///   added, modified or removed (as the builder counts its own `filesChanged`), `sync` the whole result.
/// - `Ok(None)` (another writer process owns the root): internal error `held_by()` named
///   `LockUnavailableError`. The builder's answer carries no message for this case, so the caller supplies it;
///   `held_by` is called only here.
/// - `LockUnavailable(m)`: internal error `m` named `LockUnavailableError`.
/// - `Failed(m)`: internal error `m` named `Error`.
/// - `NotHeld(_)` (the builder holds no handle on the root): `{"routed": false, "reason": "the index builder
///   does not hold the root"}`. It matches the variant, never the message text.
pub(super) fn sync_answer(
    outcome: Option<Result<Option<SyncResult>, WatchSyncError>>,
    held_by: &dyn Fn() -> String,
) -> Result<Value, (ErrorCode, String, Option<&'static str>)> {
    match outcome {
        None => Ok(json!({"routed": false, "reason": "the index builder is not running"})),
        Some(Ok(Some(sync))) => Ok(json!({"routed": true, "result": {
            "filesChanged": sync_files_changed(&sync),
            "sync": sync,
        }})),
        Some(Ok(None)) => Err((ErrorCode::InternalError, held_by(), Some("LockUnavailableError"))),
        Some(Err(WatchSyncError::LockUnavailable(message))) => {
            Err((ErrorCode::InternalError, message, Some("LockUnavailableError")))
        }
        Some(Err(WatchSyncError::Failed(message))) => Err((ErrorCode::InternalError, message, Some("Error"))),
        Some(Err(WatchSyncError::NotHeld(_))) => {
            Ok(json!({"routed": false, "reason": "the index builder does not hold the root"}))
        }
    }
}

/// The `ccting/indexWriteEvent` notification carrying `progress` (compact JSON, no newline), as the fork's CLI
/// wire streams a routed `init` or `index`'s progress to the CLI ahead of its reply:
/// `{"jsonrpc":"2.0","method":"ccting/indexWriteEvent","params":{"event":{"kind":"progress","progress":<P>}}}`,
/// with `<P>` the report as `IndexProgress` serializes it.
pub(super) fn index_write_event_line(progress: &IndexProgress) -> String {
    json!({
        "jsonrpc": "2.0",
        "method": "ccting/indexWriteEvent",
        "params": {"event": {"kind": "progress", "progress": progress}},
    })
    .to_string()
}
