//! `Session::index_write`: the `ccting/indexWrite` request.

use super::builder_write_answer::builder_write_answer;
use super::builder_write_answer::index_write_event_line;
use super::builder_write_answer::sync_answer;
use super::Session;
use server_builder_api::ProjectBuilder;
use ::builder_protocol::SeedOutcome;
use index_data::{IndexProgress, SyncResult};
use ::host_lock_writer::{writer_lock_held_message, WRITER_LOCK_FILE};
use ::host_lock_index::writer_pid_path_in;
use ::server_core_projects::projects::{folder_key, OpenProjects};
use ::server_core_wire::protocol::ErrorCode;
use ::watch_sync_errors::WatchSyncError;
use serde_json::{json, Value};
use std::path::Path;

/// The fork's index-write ops and `uninit`; this server routes `sync`, `seed`, `init`, `index` and `uninit` and
/// answers the others as not routed.
const FORK_OPS: [&str; 7] = ["init", "index", "reindex", "sync", "seed", "release", "uninit"];

type WriteReply = Result<Value, (ErrorCode, String, Option<&'static str>)>;

impl Session {
    /// Only a CLI control connection can request writes. Validate the operation, absolute root
    /// and folder before asking the builder. Sync uses the request's folder for both the hold
    /// and the writer lock. Rebuild and removal fence the corresponding open project.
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
        let key = folder_key(root, folder);
        let held_by = || {
            let existing = ::builder_folder::read_writer_lock_in(root, key.as_deref(), WRITER_LOCK_FILE);
            writer_lock_held_message(
                existing.as_ref(),
                &writer_pid_path_in(root, key.as_deref(), WRITER_LOCK_FILE),
            )
        };
        sync_answer(held_sync(builder.as_ref(), root, key.as_deref()), &held_by)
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
    builder: &dyn ProjectBuilder<watch_sync_errors::WatchSyncError, tool_protocol::PathsSync>,
    op: &str,
    root: &Path,
    folder: Option<&str>,
    quiet: bool,
    events: &mut dyn FnMut(&str),
) -> WriteReply {
    let mut progress = |report: &IndexProgress| events(&index_write_event_line(report));
    match op {
        "seed" => Ok(seed_answer(builder.seed_in(root, folder_key(root, folder).as_deref()))),
        "init" => builder_write_answer(builder.init_with_progress(root, folder, &mut progress)),
        "index" => {
            builder_write_answer(projects.release_fenced_in(root, folder, || {
                builder.index_with_progress(root, folder, quiet, &mut progress)
            }))
        }
        _ => {
            let removed = projects.release_fenced_in(root, folder, || builder.remove_index(root, folder));
            builder_write_answer(removed.map(|r| r.map(|removed| json!({"removed": removed}))))
        }
    }
}

/// `ProjectBuilder::sync_in` on `root` in the folder `folder` keys; when the builder does not hold the root there,
/// it is asked to hold it (`ensure_in` anchored at the root itself, in that folder) and the sync is asked once more,
/// and that second answer stands, a `NotHeld` included. Any other first answer stands as it is.
fn held_sync(
    builder: &dyn ProjectBuilder<watch_sync_errors::WatchSyncError, tool_protocol::PathsSync>,
    root: &Path,
    folder: Option<&str>,
) -> Option<Result<Option<SyncResult>, WatchSyncError>> {
    match builder.sync_in(root, folder) {
        Some(Err(WatchSyncError::NotHeld(_))) => {
            builder.ensure_in(root, root, folder);
            builder.sync_in(root, folder)
        }
        first => first,
    }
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
