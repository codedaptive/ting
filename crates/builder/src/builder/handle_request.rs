use std::path::Path;
use std::time::Duration;

use super::asked_key::asked_key;
use super::catch_up_layer::catch_up_layer;
use super::catch_up_start::catch_up_start;
use super::caught_up::caught_up;
use super::clean_up_queue::clean_up_queue;
use super::ensure_root::ensure_root;
use super::gone_layer_failure::gone_layer_failure;
use super::session_start_queued::SessionStartQueued;
use super::index_root::index_root;
use super::init_root::init_root;
use super::hold_key::HoldKey;
use super::layer_state_of::layer_state_of;
use super::nearest_root::nearest_root;
use super::push_queue_places::push_queue_places;
use super::queue_at_session_start::queue_at_session_start;
use super::queue_empty::queue_empty;
use super::queue_place_of::queue_place_of;
use super::register_root::register_root;
use super::release_root::release_root;
use super::remove_index_root::remove_index_root;
use super::maintenance::run_maintenance;
use super::seed_worktree::seed_worktree;
use super::service_shared::ServiceShared;
use super::sync_paths_root::sync_paths_root;
use super::sync_reply::sync_reply;
use super::sync_root::sync_root;
use super::{BuildAnswer, BuilderReply, BuilderRequest, BuilderToServer, EnsureOutcome};
use crate::folder::is_absent;
use ::shared::git::canonical_path;
use ::watch_sync::WatchSyncError;

pub(super) fn handle_request(shared: &ServiceShared, request: BuilderRequest) {
    let id = request.id();
    let asked = asked_key(&request, |root, folder| HoldKey::of(Path::new(root), folder), |path, folder| {
        project_key(shared, path, folder)
    });
    if let Some(key) = &asked {
        shared.lock().queue.ask(&key.root, key.folder.as_deref());
        shared.notify();
        push_queue_places(shared);
    }
    let result = answer(shared, request, id);
    if let Some(key) = &asked {
        shared.lock().queue.stop_asking(&key.root, key.folder.as_deref());
    }
    (shared.options.send)(&BuilderToServer::Reply(reply(id, result)));
}

fn project_key(shared: &ServiceShared, project_path: &str, folder: Option<&str>) -> HoldKey {
    let path = canonical_path(Path::new(project_path));
    let root = nearest_root(&shared.options.state_dir, &path, folder);
    HoldKey::of(&root, folder)
}

fn answer(shared: &ServiceShared, request: BuilderRequest, id: u64) -> Result<Option<serde_json::Value>, WatchSyncError> {
    match request {
        BuilderRequest::Ensure { project_path, .. } if is_absent(&canonical_path(Path::new(&project_path))) => {
            Ok(serde_json::to_value(EnsureOutcome::Failed { message: format!("{project_path} is gone") }).ok())
        }
        BuilderRequest::Ensure { project_path, folder, .. } => {
            let key = project_key(shared, &project_path, folder.as_deref());
            if let Some(message) = gone_layer_failure(shared, &key) {
                return Ok(serde_json::to_value(EnsureOutcome::Failed { message }).ok());
            }
            Ok(serde_json::to_value(ensure_root(shared, &project_path, folder.as_deref())).ok())
        }
        BuilderRequest::SessionStart { project_path, folder, .. } => {
            let key = project_key(shared, &project_path, folder.as_deref());
            if gone_layer_failure(shared, &key).is_some() {
                return Ok(serde_json::to_value(SessionStartQueued::Nothing).ok());
            }
            Ok(serde_json::to_value(queue_at_session_start(shared, &project_path, folder.as_deref())).ok())
        }
        BuilderRequest::SeedWorktree { project_path, folder, .. } => {
            Ok(serde_json::to_value(seed_worktree(shared, Path::new(&project_path), folder.as_deref())).ok())
        }
        BuilderRequest::CaughtUp { root, folder, .. } => {
            caught_up(shared, &root, folder.as_deref());
            Ok(None)
        }
        BuilderRequest::Sync { root, folder, .. } => {
            sync_root(shared, &root, folder.as_deref()).map(|synced| Some(sync_reply(&synced)))
        }
        BuilderRequest::SyncPaths { root, paths, folder, .. } => {
            sync_paths_root(shared, &root, &paths, folder.as_deref()).map(|answer| serde_json::to_value(answer).ok())
        }
        BuilderRequest::CatchUpLayer { root, timeout_ms, folder, .. } => {
            catch_up_layer(shared, &root, Duration::from_millis(timeout_ms), folder.as_deref())
                .map(|answer| serde_json::to_value(answer).ok())
        }
        BuilderRequest::CatchUpStart { root, folder, .. } => {
            catch_up_start(shared, &root, folder.as_deref()).map(|()| None)
        }
        BuilderRequest::LayerState { root, folder, .. } => {
            layer_state_of(shared, &root, folder.as_deref()).map(|state| state.and_then(|s| serde_json::to_value(s).ok()))
        }
        BuilderRequest::Release { root, folder, .. } => {
            release_root(shared, &root, folder.as_deref());
            Ok(None)
        }
        BuilderRequest::CleanUpQueue { .. } => {
            clean_up_queue(shared).map(|n| Some(serde_json::json!({ "removed": n })))
        }
        BuilderRequest::RunMaintenance { .. } => {
            run_maintenance(shared).map(|report| Some(serde_json::json!(report)))
        }
        BuilderRequest::QueueEmpty { .. } => Ok(Some(serde_json::json!({ "empty": queue_empty(shared) }))),
        BuilderRequest::Register { root, base, kind, folder, .. } => {
            register_root(shared, &root, &base, kind, folder.as_deref()).map(|rec| serde_json::to_value(rec).ok())
        }
        BuilderRequest::QueuePlace { root, folder, .. } => {
            Ok(serde_json::to_value(queue_place_of(shared, &root, folder.as_deref())).ok())
        }
        BuilderRequest::Init { root, folder, .. } => {
            init_root(shared, &root, folder.as_deref(), id).map(|answer| serde_json::to_value(answer).ok())
        }
        BuilderRequest::Index { root, folder, quiet, .. } => index_root(shared, &root, folder.as_deref(), quiet, id)
            .map(|result| serde_json::to_value(BuildAnswer::from(&result)).ok()),
        BuilderRequest::RemoveIndex { root, folder, .. } => remove_index_root(shared, &root, folder.as_deref())
            .map(|removed| Some(serde_json::json!({ "removed": removed }))),
    }
}

pub(super) fn reply(id: u64, result: Result<Option<serde_json::Value>, WatchSyncError>) -> BuilderReply {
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
