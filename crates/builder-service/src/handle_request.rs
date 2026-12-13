use builder_commands::{
    catch_up_layer, index_root, init_root, register_root, remove_index_root, sync_paths_root, sync_root,
};
use builder_ensure::{ensure_root, seed_worktree};
use builder_holds::{caught_up, release_root, ServiceShared};
use builder_maintenance::run_maintenance;
use builder_protocol::{BuildAnswer, BuilderReply, BuilderRequest, BuilderToServer, SyncAnswer};
use index::SyncResult;
use std::path::Path;
use std::time::Duration;
use watch_sync::WatchSyncError;

/// Runs `request` for the index folder it names (`folder`; absent is the default folder) and sends its one reply,
/// whatever happens: `ensure` answers its `EnsureOutcome`, `seedWorktree` its
/// `SeedOutcome` (`seed_worktree`; a seed that failed is still an `ok` reply), `sync` `{ "filesChanged": n, "sync":
/// <SyncAnswer> }` (`n` the files added, changed or removed; `sync` absent and `n` 0 for a root another process owns),
/// `syncPaths` its `PathsSync` (`{ "accepted", "refused", "changed" }`), `catchUpLayer` its `CatchUpOutcome`
/// (`catch_up_layer`: `{ "kind": "caughtUp" }` or `{ "kind": "timedOut" }`), `cleanUpQueue` `{ "removed": n }`,
/// `runMaintenance` its `MaintenanceReport`, `register` the `RegisteredProject` record written (`register_root`),
/// `init` its `InitAnswer` (`init_root`), `index` the rebuild's `BuildAnswer` (`index_root`, which leaves
/// `errors.log` alone when the request is `quiet`), `removeIndex`
/// `{ "removed": bool }` (`remove_index_root`), and `caughtUp` and `release` nothing. A failure is an `ok: false` reply
/// with the message and its error name (`LockUnavailableError` for contention, `NotHeldError` for a root the builder
/// does not hold, else `Error`). `init` and `index` also push their build's progress (`progress` pushes whose `request`
/// is the request's id) before the reply. Blocks for as long as the request takes; `BuilderService::serve` runs each
/// request on its own thread.
pub(crate) fn handle_request(shared: &ServiceShared, request: BuilderRequest) {
    let id = request.id();
    let result = match request {
        BuilderRequest::Ensure { project_path, folder, .. } => {
            Ok(serde_json::to_value(ensure_root(shared, &project_path, folder.as_deref())).ok())
        }
        BuilderRequest::SeedWorktree { project_path, folder, .. } => {
            Ok(serde_json::to_value(seed_worktree(shared, Path::new(&project_path), folder.as_deref())).ok())
        }
        BuilderRequest::CaughtUp { root, folder, .. } => {
            caught_up(shared, &root, folder.as_deref());
            Ok(None)
        }
        BuilderRequest::Sync { root, folder, .. } => {
            sync_root(shared, &root, folder.as_deref()).map(|synced| Some(sync_reply(synced.as_ref())))
        }
        BuilderRequest::SyncPaths { root, paths, folder, .. } => {
            sync_paths_root(shared, &root, &paths, folder.as_deref()).map(|answer| serde_json::to_value(answer).ok())
        }
        BuilderRequest::CatchUpLayer { root, timeout_ms, folder, .. } => {
            catch_up_layer(shared, &root, Duration::from_millis(timeout_ms), folder.as_deref())
                .map(|answer| serde_json::to_value(answer).ok())
        }
        BuilderRequest::Release { root, folder, .. } => {
            release_root(shared, &root, folder.as_deref());
            Ok(None)
        }
        BuilderRequest::CleanUpQueue { .. } => {
            clean_up_queue(shared).map(|n| Some(serde_json::json!({ "removed": n })))
        }
        BuilderRequest::RunMaintenance { .. } => run_maintenance(shared).map(|report| Some(serde_json::json!(report))),
        BuilderRequest::Register { root, base, kind, folder, .. } => {
            register_root(shared, &root, &base, kind, folder.as_deref()).map(|rec| serde_json::to_value(rec).ok())
        }
        BuilderRequest::Init { root, folder, .. } => {
            init_root(shared, &root, folder.as_deref(), id).map(|answer| serde_json::to_value(answer).ok())
        }
        BuilderRequest::Index { root, folder, quiet, .. } => index_root(shared, &root, folder.as_deref(), quiet, id)
            .map(|result| serde_json::to_value(BuildAnswer::from(&result)).ok()),
        BuilderRequest::RemoveIndex { root, folder, .. } => remove_index_root(shared, &root, folder.as_deref())
            .map(|removed| Some(serde_json::json!({ "removed": removed }))),
    };
    (shared.options.send)(&BuilderToServer::Reply(reply(id, result)));
}

/// The `sync` reply's result: the files added, changed or removed as `filesChanged`, with the whole result as `sync`;
/// a root another process owns (`None`) is `filesChanged` 0 with no `sync`.
fn sync_reply(synced: Option<&SyncResult>) -> serde_json::Value {
    match synced {
        Some(result) => serde_json::json!({
            "filesChanged": result.added.len() + result.modified.len() + result.removed.len(),
            "sync": SyncAnswer::from(result),
        }),
        None => serde_json::json!({ "filesChanged": 0 }),
    }
}

/// The reply for request `id`.
pub(crate) fn reply(id: u64, result: Result<Option<serde_json::Value>, WatchSyncError>) -> BuilderReply {
    match result {
        Ok(result) => BuilderReply { id, ok: true, result, error: None, error_name: None },
        Err(error) => {
            let name = match error {
                WatchSyncError::LockUnavailable(_) => "LockUnavailableError",
                WatchSyncError::Failed(_) => "Error",
                WatchSyncError::NotHeld(_) => "NotHeldError",
            };
            BuilderReply {
                id,
                ok: false,
                result: None,
                error: Some(error.message().to_string()),
                error_name: Some(name.to_string()),
            }
        }
    }
}

/// Serialize cleanup with queue operations and report a queue failure through the builder's request path.
pub(crate) fn clean_up_queue(shared: &ServiceShared) -> Result<usize, WatchSyncError> {
    shared.lock().queue.clean_up().map_err(|error| WatchSyncError::Failed(error.to_string()))
}
