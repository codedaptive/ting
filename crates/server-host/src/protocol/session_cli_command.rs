use super::absolute_param::absolute_param;
use super::asks_for_json::asks_for_json;
use super::building_queue_place::building_queue_place;
use super::cli_root::CliRoot;
use super::not_initialized_error::not_initialized_error;
use super::rebuild_over_finished_index::rebuild_over_finished_index;
use super::seed_worktree_index_in::seed_worktree_index_in;
use super::status_builder_reads::status_builder_reads;
use super::system_clock::SystemClock;
use super::Session;
use crate::builder::BuilderFreshSync;
use crate::engine::Engine;
use ::server_core::anchor::resolve_repo_anchor;
use ::server_core::deadline::{resolve_status_deadline, Deadline, STATUS_DEADLINE_ENV};
use ::server_core::projects::folder_key;
use ::server_core::protocol::building_answer::building_answer;
use ::server_core::protocol::is_older_format;
use ::server_core::protocol::{CliCommandAnswer, CliCommandCall, CliCommandRequest, ErrorCode, FreshSync, LayerState, QueuePlace, QueuedPlace};
use ::server_core::savings::HostSavings;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::Arc;

impl Session {
    pub(super) fn cli_command(
        &self,
        params: Option<&Value>,
    ) -> Result<Value, (ErrorCode, String, Option<&'static str>)> {
        if !self.control_client {
            let message = "ccting/cliCommand is only for the ccting CLI".to_string();
            return Err((ErrorCode::InvalidRequest, message, None));
        }
        let unnamed = |(code, message)| (code, message, None);
        absolute_param(params, "launchDir").map_err(unnamed)?;
        absolute_param(params, "start").map_err(unnamed)?;
        let request = serde_json::from_value::<CliCommandRequest>(params.cloned().unwrap_or_default())
            .map_err(|e| (ErrorCode::InvalidParams, format!("Invalid params: {e}"), None))?;
        let Some(command) = self.engine.registry.cli_command(&request.command) else {
            let message = format!("Unknown CLI command: {}", request.command);
            return Err((ErrorCode::InvalidParams, message, None));
        };
        let own = command.picks_its_own_index();
        let no_wait = !own && command.answers_without_builder();
        let deadline = if no_wait {
            Deadline::after(
                Arc::new(SystemClock),
                resolve_status_deadline(request.env.get(STATUS_DEADLINE_ENV).map(String::as_str)),
            )
        } else {
            Deadline::unbounded()
        };
        let (picked, (layer_state, queue_place, not_read_in_time)) = if own {
            (command.own_index_root(&request), BuilderReads::default())
        } else {
            let (picked, reads) = pick_root(&self.engine, &request, no_wait.then_some(&deadline));
            match picked {
                CliRoot::Ready(root) => (Some(root), reads),
                CliRoot::Building(root) => {
                    let json = asks_for_json(&request.command, &request.args) || command.asks_for_json(&request);
                    return first_build_answer(&self.engine, &request, &root, no_wait.then_some(reads), json);
                }
                CliRoot::Missing => return Err(not_initialized_error(&request.start)),
            }
        };
        let key = folder_key(picked.as_deref().unwrap_or(&request.start), request.folder.as_deref());
        let index_root = match picked {
            Some(root) if !no_wait => held_root(&self.engine, root, key.as_deref()),
            Some(root) => root,
            None => request.start.clone(),
        };
        let fresh_sync = self.engine.builder.clone().map(|builder| BuilderFreshSync::new_in(builder, key));
        let call = CliCommandCall {
            request: &request,
            deadline,
            not_read_in_time,
            layer_state,
            queue_place,
            rebuild_in_progress: !self.engine.projects.is_fenced_in(&index_root, request.folder.as_deref())
                && rebuild_over_finished_index(&index_root, request.folder.as_deref()),
            index_root,
            projects: self.engine.projects.clone(),
            fresh_sync: fresh_sync.map(|handle| Arc::new(handle) as Arc<dyn FreshSync>),
            savings: Some(HostSavings::from_env(
                self.engine.savings_dir.clone(),
                &|name| request.env.get(name).cloned(),
                Default::default(),
                &mut std::io::sink(),
            )),
        };
        serde_json::to_value(command.answer(&call))
            .map_err(|e| (ErrorCode::InternalError, format!("Internal error: {e}"), None))
    }
}

type BuilderReads = (Option<LayerState>, Option<QueuePlace>, Vec<&'static str>);

fn pick_root(engine: &Engine, request: &CliCommandRequest, deadline: Option<&Deadline>) -> (CliRoot, BuilderReads) {
    let folder = request.folder.as_deref();
    let Some(deadline) = deadline else {
        return (CliRoot::pick(engine, &request.start, request.start_is_root, folder), BuilderReads::default());
    };
    let picked = CliRoot::pick_without_builder(engine, &request.start, request.start_is_root, folder);
    let root = match &picked {
        CliRoot::Ready(root) | CliRoot::Building(root) => root,
        CliRoot::Missing => return (CliRoot::Missing, BuilderReads::default()),
    };
    let key = folder_key(root, folder);
    let (state, place, mut late) = status_builder_reads(engine.builder.clone(), root, key.as_deref(), deadline);
    if state.is_none() {
        let on_disk = engine.overlay_built_on_disk(root, key.as_deref());
        if on_disk.is_some() {
            late.retain(|part| *part != "layerBuild");
        }
        match on_disk {
            Some(true) => return (picked, (Some(LayerState::Built), place, late)),
            Some(false) => return (CliRoot::Building(root.clone()), (None, place, late)),
            None => {}
        }
    }
    let reads = (state, place, late);
    let report_layer = matches!(reads.0, Some(LayerState::Queued | LayerState::Running | LayerState::Failed { .. }));
    match picked {
        CliRoot::Building(root) if report_layer || !reads.2.is_empty() => (CliRoot::Ready(root), reads),
        CliRoot::Building(root) if is_older_format(reads.0.as_ref(), reads.1.as_ref()) => (CliRoot::Ready(root), reads),
        other => (other, reads),
    }
}

fn first_build_answer(
    engine: &Engine,
    request: &CliCommandRequest,
    root: &Path,
    reads: Option<BuilderReads>,
    json: bool,
) -> Result<Value, (ErrorCode, String, Option<&'static str>)> {
    let queue_place = match reads {
        None => building_queue_place(engine, root, request.folder.as_deref()),
        Some((_, Some(QueuePlace::Queued { jobs_ahead, cold_builds_ahead }), _)) => {
            Some(QueuedPlace { jobs_ahead, cold_builds_ahead })
        }
        Some(_) => None,
    };
    let (line, exit_code) = building_answer(root, queue_place, json);
    let answer = CliCommandAnswer { stdout: format!("{line}\n"), stderr: String::new(), exit_code };
    serde_json::to_value(answer).map_err(|e| (ErrorCode::InternalError, format!("Internal error: {e}"), None))
}

fn held_root(engine: &Engine, index_root: PathBuf, folder: Option<&str>) -> PathBuf {
    seed_worktree_index_in(engine, &index_root, &resolve_repo_anchor(&index_root), Some(&index_root), folder);
    index_root
}
