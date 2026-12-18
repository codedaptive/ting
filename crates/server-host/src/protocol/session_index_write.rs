use super::builder_write_answer::builder_write_answer;
use super::building_queue_place::building_queue_place;
use super::index_write_event_line::index_write_event_line;
use super::sync_answer::sync_answer;
use super::cli_root::CliRoot;
use super::Session;
use crate::builder::{ProjectBuilder, ProjectEnsureOutcome};
use ::builder::{BuildProgress, SeedOutcome};
use ::host_lock::writer::{writer_lock_held_message, writer_pid_path_in, WRITER_LOCK_FILE};
use ::server_core::projects::{folder_key, OpenProjects};
use ::server_core::protocol::{ErrorCode, QueuedPlace};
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
            return builder_write(&self.engine.projects, builder.as_ref(), op, root, folder, quiet, events);
        }
        let building = matches!(CliRoot::pick(&self.engine, root, true, folder), CliRoot::Building(_));
        let key = folder_key(root, folder);
        let held_by = || {
            let existing = ::builder::read_writer_lock_in(root, key.as_deref(), WRITER_LOCK_FILE);
            writer_lock_held_message(existing.as_ref(), &writer_pid_path_in(root, key.as_deref(), WRITER_LOCK_FILE))
        };
        let queue_place = || building_queue_place(&self.engine, root, folder);
        held_sync(builder.as_ref(), root, key.as_deref(), building, &held_by, &queue_place, || {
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

/// A routed `seed`, `init`, `index` or `uninit` of `root` in the index folder `folder`, asked of the builder and
/// answered when it is done. `seed` is asked in `folder`'s key at the root (`folder_key`) and answers as
/// `seed_answer` says, the others as `builder_write_answer` says. An
/// `index` or `uninit` runs inside `projects.release_fenced_in` on the root and folder (spec rule 40's `uninit`
/// bullet; for `index` the fence is the server's own choice): the server lets go of its handle there once the calls
/// using it have finished, and opens none of that root and folder until the builder has answered, since the builder
/// rebuilds or deletes that index; a tool call meanwhile waits. An `uninit`'s result is `{"removed": bool}`, true
/// when an index folder was deleted. An `init` or `index` asks the builder's `init_with_progress` or
/// `index_with_progress` and hands `events` each progress report as an `index_write_event_line` as it comes.
fn builder_write(
    projects: &OpenProjects,
    builder: &dyn ProjectBuilder,
    op: &str,
    root: &Path,
    folder: Option<&str>,
    quiet: bool,
    events: &mut dyn FnMut(&str),
) -> WriteReply {
    let mut progress = |report: &BuildProgress| events(&index_write_event_line(report));
    match op {
        "seed" => Ok(seed_answer(builder.seed_in(root, folder_key(root, folder).as_deref()))),
        "init" => builder_write_answer(builder.init_with_progress(root, folder, &mut progress)),
        "index" => builder_write_answer(projects.release_fenced_in(root, folder, || {
            builder.index_with_progress(root, folder, quiet, &mut progress)
        })),
        _ => {
            let removed = projects.release_fenced_in(root, folder, || builder.remove_index(root, folder));
            builder_write_answer(removed.map(|r| r.map(|removed| json!({"removed": removed}))))
        }
    }
}

pub(super) fn held_sync(
    builder: &dyn ProjectBuilder,
    root: &Path,
    folder: Option<&str>,
    building: bool,
    held_by: &dyn Fn() -> String,
    queue_place: &dyn Fn() -> Option<QueuedPlace>,
    needs_rebuild: impl FnOnce() -> bool,
) -> WriteReply {
    let pending = || {
        let mut result = serde_json::Map::new();
        result.insert("building".into(), true.into());
        if let Some(place) = queue_place() {
            place.write_json(&mut result);
        }
        Ok(json!({"routed": true, "result": result}))
    };
    if building {
        return pending();
    }
    let first = builder.sync_in(root, folder);
    if !matches!(first, Some(Err(WatchSyncError::NotHeld(_)))) {
        return sync_answer(first, held_by);
    }
    if let ProjectEnsureOutcome::Building { .. } = builder.ensure_in(root, root, folder) {
        return pending();
    }
    let retry = builder.sync_in(root, folder);
    if matches!(retry, Some(Err(WatchSyncError::NotHeld(_)))) && needs_rebuild() {
        return pending();
    }
    sync_answer(retry, held_by)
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
