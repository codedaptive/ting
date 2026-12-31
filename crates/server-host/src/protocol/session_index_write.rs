use super::builder_write_answer::builder_write_answer;
use super::building_write_reply::building_write_reply;
use super::index_write_event_line::index_write_event_line;
use super::noop_sync_proven::noop_sync_proven;
use super::read_noop_sync_facts::read_noop_sync_facts;
use super::sync_answer::sync_answer;
use super::up_to_date_sync_answer::up_to_date_sync_answer;
use ::server_core::deadline::{resolve_status_deadline, STATUS_DEADLINE_ENV};
use super::cli_root::CliRoot;
use super::Session;
use crate::builder::{ProjectBuilder, ProjectEnsureOutcome};
use crate::engine::Engine;
use ::builder::BuildProgress;
use ::server_core::projects::folder_key;
use ::server_core::protocol::{lineage_guidance, ErrorCode, QueuePlace, QueuedPlace};
use ::shared::git::canonical_path;
use ::store::location::database_path_in;
use ::watch_sync::WatchSyncError;
use serde_json::{json, Value};
use std::path::Path;

const FORK_OPS: [&str; 6] = ["init", "index", "reindex", "sync", "release", "uninit"];

type WriteReply = Result<Value, (ErrorCode, String, Option<&'static str>)>;

impl Session {
    pub(super) fn index_write(&self, params: Option<&Value>, events: &mut dyn FnMut(&str)) -> WriteReply {
        if !self.control_client {
            let message = "ccting/indexWrite is only for the ccting CLI".to_string();
            return Err((ErrorCode::InvalidRequest, message, None));
        }
        let (op, root, folder, quiet) =
            write_request(params).map_err(|message| (ErrorCode::InvalidParams, message, None))?;
        if matches!(op, "reindex" | "release") {
            let reason = "this server routes only sync, init, index and uninit";
            return Ok(json!({"routed": false, "reason": reason}));
        }
        if let Some(levels) = (op != "uninit").then(|| self.engine.lineage_over(root)).flatten() {
            return Ok(guidance_reply(root, levels));
        }
        let Some(builder) = &self.engine.builder else {
            return Ok(json!({"routed": false, "reason": "the server has no index builder"}));
        };
        if op != "sync" {
            return builder_write(&self.engine, builder.as_ref(), op, root, folder, quiet, events);
        }
        let key = folder_key(root, folder);
        let queue_place = || builder.queue_place_in(root, key.as_deref(), true);
        let bound = resolve_status_deadline(std::env::var(STATUS_DEADLINE_ENV).ok().as_deref());
        if noop_sync_proven(&read_noop_sync_facts(&self.engine, builder, root, folder, key.as_deref(), bound)) {
            return sync_answer(Some(Ok(up_to_date_sync_answer())), &queue_place);
        }
        let building = matches!(CliRoot::pick_for_sync(&self.engine, root, folder), CliRoot::Building(_));
        held_sync(builder.as_ref(), root, key.as_deref(), building, &queue_place, || {
            ::store::Store::needs_rebuild(&database_path_in(root, folder))
        })
    }
}

fn write_request(params: Option<&Value>) -> Result<(&str, &Path, Option<&str>, bool), String> {
    let op = match params.and_then(|p| p.get("op")) {
        Some(Value::String(op)) if FORK_OPS.contains(&op.as_str()) => op.as_str(),
        Some(Value::String(op)) => return Err(format!("Unknown op: {op}")),
        Some(other) => return Err(format!("Unknown op: {other}")),
        None => return Err("Unknown op: undefined".to_string()),
    };
    let root = match params.and_then(|p| p.get("root")).and_then(Value::as_str) {
        Some(root) if !root.trim().is_empty() => root,
        _ => return Err("Missing root".to_string()),
    };
    if !Path::new(root).is_absolute() {
        return Err(format!("The root must be an absolute path: {root}"));
    }
    let (folder, quiet) = folder_and_quiet(params).ok_or_else(|| "Invalid folder".to_string())?;
    Ok((op, Path::new(root), folder, quiet))
}

fn guidance_reply(root: &Path, levels: usize) -> Value {
    json!({"lineageGuidance": lineage_guidance(root, levels)})
}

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
    let key = folder_key(root, folder);
    let builder_folder = key.as_deref();
    let projects = &engine.projects;
    let queue_place = || builder.queue_place_in(root, builder_folder, true);
    let mut progress = |report: &BuildProgress| events(&index_write_event_line(report));
    match op {
        "init" => builder_write_answer(builder.init_with_progress(root, builder_folder, &mut progress), &queue_place),
        "index" => builder_write_answer(projects.release_fenced_in(root, folder, || {
            builder.index_with_progress(root, builder_folder, quiet, &mut progress)
        }), &queue_place),
        _ => builder_write_answer(projects.release_fenced_in(root, folder, || {
            let _fence = ::repo_state::fence_freshness_measurements(&database_path_in(&canonical_path(root), folder));
            builder.remove_index(root, builder_folder)
        }), &queue_place),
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
        ProjectEnsureOutcome::OverCeiling { root, levels } => return Ok(guidance_reply(&root, levels)),
        _ => {}
    }
    let retry = builder.sync_in(root, folder);
    if matches!(retry, Some(Err(WatchSyncError::NotHeld(_)))) && needs_rebuild() {
        return pending();
    }
    sync_answer(retry, queue_place)
}
