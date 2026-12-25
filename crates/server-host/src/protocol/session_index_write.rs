use super::builder_write_answer::builder_write_answer;
use super::building_write_reply::building_write_reply;
use super::folder_database_path::folder_database_path;
use super::index_write_event_line::index_write_event_line;
use super::sync_answer::sync_answer;
use super::cli_root::CliRoot;
use super::Session;
use crate::builder::{ProjectBuilder, ProjectEnsureOutcome};
use crate::engine::Engine;
use ::builder::{BuildProgress, SeedOutcome};
use ::server_core::anchor::server_data_folder;
use ::server_core::projects::folder_key;
use ::server_core::protocol::{ErrorCode, QueuePlace, QueuedPlace};
use ::shared::git::canonical_with_missing_tail;
use ::watch_sync::WatchSyncError;
use serde_json::{json, Value};
use std::path::Path;

const FORK_OPS: [&str; 7] = ["init", "index", "reindex", "sync", "seed", "release", "uninit"];

type WriteReply = Result<Value, (ErrorCode, String, Option<&'static str>)>;

impl Session {
    pub(super) fn index_write(&self, params: Option<&Value>, events: &mut dyn FnMut(&str)) -> WriteReply {
        if !self.control_client {
            let message = "ccting/indexWrite is only for the ccting CLI".to_string();
            return Err((ErrorCode::InvalidRequest, message, None));
        }
        let invalid = |message: String| Err((ErrorCode::InvalidParams, message, None));
        let op = match params.and_then(|p| p.get("op")) {
            Some(Value::String(op)) if FORK_OPS.contains(&op.as_str()) => op.as_str(),
            Some(Value::String(op)) => return invalid(format!("Unknown op: {op}")),
            Some(other) => return invalid(format!("Unknown op: {other}")),
            None => return invalid("Unknown op: undefined".to_string()),
        };
        let root = match params.and_then(|p| p.get("root")).and_then(Value::as_str) {
            Some(root) if !root.trim().is_empty() => root,
            _ => return invalid("Missing root".to_string()),
        };
        if !Path::new(root).is_absolute() {
            return invalid(format!("The root must be an absolute path: {root}"));
        }
        let Some((folder, quiet)) = folder_and_quiet(params) else {
            return invalid("Invalid folder".to_string());
        };
        if matches!(op, "reindex" | "release") {
            let reason = "this server routes only sync, seed, init, index and uninit";
            return Ok(json!({"routed": false, "reason": reason}));
        }
        let Some(builder) = &self.engine.builder else {
            return Ok(json!({"routed": false, "reason": "the server has no index builder"}));
        };
        let root = Path::new(root);
        if op != "sync" {
            return builder_write(&self.engine, builder.as_ref(), op, root, folder, quiet, events);
        }
        let building = match CliRoot::pick(&self.engine, root, true, folder) {
            CliRoot::Failed(message) => return Err((ErrorCode::InvalidParams, message, None)),
            picked => matches!(picked, CliRoot::Building(_)),
        };
        if let Some(message) = self.engine.gone_layer_base(root) {
            return Err((ErrorCode::InvalidParams, message, None));
        }
        let key = folder_key(root, folder);
        let queue_place = || builder.queue_place_in(root, key.as_deref(), true);
        held_sync(builder.as_ref(), root, key.as_deref(), building, &queue_place, || {
            ::store::Store::needs_rebuild(&::store::location::database_path_in(root, folder))
        })
    }
}

/// The request's `folder` (the CLI's raw `CCTING_DIR`; None when absent or null) and `quiet` (false when absent
/// or not a bool); None when `folder` is neither a string nor null.
fn folder_and_quiet(params: Option<&Value>) -> Option<(Option<&str>, bool)> {
    let folder = match params.and_then(|p| p.get("folder")) {
        None | Some(Value::Null) => None,
        Some(Value::String(folder)) => Some(folder.as_str()),
        Some(_) => return None,
    };
    let quiet = params.and_then(|p| p.get("quiet")).and_then(Value::as_bool).unwrap_or(false);
    Some((folder, quiet))
}

fn builder_write(
    engine: &Engine,
    builder: &dyn ProjectBuilder,
    op: &str,
    root: &Path,
    folder: Option<&str>,
    quiet: bool,
    events: &mut dyn FnMut(&str),
) -> WriteReply {
    let projects = &engine.projects;
    let queue_place = || builder.queue_place_in(root, folder_key(root, folder).as_deref(), true);
    let mut progress = |report: &BuildProgress| events(&index_write_event_line(report));
    match op {
        "seed" => Ok(seed_answer(builder.seed_in(root, folder_key(root, folder).as_deref()))),
        "init" => builder_write_answer(builder.init_with_progress(root, folder, &mut progress), &queue_place),
        "index" => builder_write_answer(projects.release_fenced_in(root, folder, || {
            builder.index_with_progress(root, folder, quiet, &mut progress)
        }), &queue_place),
        _ => {
            let database =
                folder_database_path(&canonical_with_missing_tail(root), folder, server_data_folder().as_deref());
            let removed = projects.release_fenced_in(root, folder, || {
                let _measurements = ::repo_state::fence_freshness_measurements(&database);
                builder.remove_index(root, folder)
            });
            builder_write_answer(removed, &queue_place)
        }
    }
}

pub(super) fn held_sync(
    builder: &dyn ProjectBuilder,
    root: &Path,
    folder: Option<&str>,
    building: bool,
    queue_place: &dyn Fn() -> Option<QueuePlace>,
    needs_rebuild: impl FnOnce() -> bool,
) -> WriteReply {
    let pending = || Ok(building_write_reply(match queue_place() {
        Some(QueuePlace::Queued { jobs_ahead, cold_builds_ahead }) => Some(QueuedPlace { jobs_ahead, cold_builds_ahead }),
        _ => None,
    }));
    if building {
        return pending();
    }
    let first = builder.sync_in(root, folder);
    if !matches!(first, Some(Err(WatchSyncError::NotHeld(_)))) {
        return sync_answer(first, queue_place);
    }
    match builder.ensure_in(root, root, folder) {
        ProjectEnsureOutcome::Building { .. } => return pending(),
        ProjectEnsureOutcome::Failed { message } => return Err((ErrorCode::InvalidParams, message, None)),
        _ => {}
    }
    let retry = builder.sync_in(root, folder);
    if matches!(retry, Some(Err(WatchSyncError::NotHeld(_)))) && needs_rebuild() {
        return pending();
    }
    sync_answer(retry, queue_place)
}

/// The `result` of a routed seed for `ProjectBuilder::seed_in`'s answer: the builder's outcome, `Failed` included,
/// since the builder answers a failed seed as a result; `None` (the builder cannot help, e.g. stopped) is not
/// routed.
fn seed_answer(outcome: Option<SeedOutcome>) -> Value {
    match outcome {
        Some(outcome) => json!({"routed": true, "result": outcome}),
        None => json!({"routed": false, "reason": "the index builder is not running"}),
    }
}
