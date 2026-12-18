use super::absolute_param::absolute_param;
use super::asks_for_json::asks_for_json;
use super::cli_root::CliRoot;
use super::not_initialized_error::not_initialized_error;
use super::rebuild_over_finished_index::rebuild_over_finished_index;
use super::seed_worktree_index_in::seed_worktree_index_in;
use super::Session;
use crate::builder::BuilderFreshSync;
use crate::engine::Engine;
use ::server_core::anchor::resolve_repo_anchor;
use ::server_core::projects::folder_key;
use ::server_core::protocol::building_exit_code::BUILDING_EXIT_CODE;
use ::server_core::protocol::building_json::building_json;
use ::server_core::protocol::building_note::building_note;
use ::server_core::protocol::{CliCommandAnswer, CliCommandCall, CliCommandRequest, ErrorCode, FreshSync, LayerState};
use ::server_core::protocol::{QueuePlace, queued_building_note};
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
        let (picked, layer_state) = if own {
            (command.own_index_root(&request), None)
        } else {
            let (picked, state) = pick_root(&self.engine, &request, no_wait);
            match picked {
                CliRoot::Ready(root) => (Some(root), state),
                CliRoot::Building(root) => {
                    let place = building_queue_place(&self.engine, &root, request.folder.as_deref());
                    return first_build_answer(&root, place, asks_for_json(&request.command, &request.args));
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
        let queue_place = self.engine.builder.as_deref().filter(|_| no_wait)
            .and_then(|builder| builder.queue_place_in(&index_root, key.as_deref()));
        let fresh_sync = self.engine.builder.clone().map(|builder| BuilderFreshSync::new_in(builder, key));
        let call = CliCommandCall {
            request: &request,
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

fn pick_root(engine: &Engine, request: &CliCommandRequest, no_wait: bool) -> (CliRoot, Option<LayerState>) {
    let folder = request.folder.as_deref();
    if !no_wait {
        return (CliRoot::pick(engine, &request.start, request.start_is_root, folder), None);
    }
    let picked = CliRoot::pick_without_builder(engine, &request.start, request.start_is_root, folder);
    let root = match &picked {
        CliRoot::Ready(root) | CliRoot::Building(root) => root,
        CliRoot::Missing => return (CliRoot::Missing, None),
    };
    let key = folder_key(root, folder);
    let state = engine.builder.as_deref().and_then(|b| b.layer_state_in(root, key.as_deref()));
    match picked {
        CliRoot::Building(root) if matches!(state, Some(LayerState::Queued | LayerState::Running | LayerState::Failed { .. })) => (CliRoot::Ready(root), state),
        other => (other, state),
    }
}

fn building_queue_place(engine: &Engine, root: &Path, folder: Option<&str>) -> Option<u32> {
    let key = folder_key(root, folder);
    match engine.builder.as_deref().and_then(|builder| builder.queue_place_in(root, key.as_deref())) {
        Some(QueuePlace::Queued { jobs_ahead }) => Some(jobs_ahead),
        _ => None,
    }
}

pub(super) fn first_build_answer(
    root: &Path,
    queue_place: Option<u32>,
    json: bool,
) -> Result<Value, (ErrorCode, String, Option<&'static str>)> {
    let line = match (json, queue_place) {
        (true, _) => building_json(root),
        (false, Some(jobs_ahead)) => queued_building_note(root, jobs_ahead),
        (false, None) => building_note(root),
    };
    let exit_code = if json { BUILDING_EXIT_CODE } else { 0 };
    let answer = CliCommandAnswer { stdout: format!("{line}\n"), stderr: String::new(), exit_code };
    serde_json::to_value(answer).map_err(|e| (ErrorCode::InternalError, format!("Internal error: {e}"), None))
}

fn held_root(engine: &Engine, index_root: PathBuf, folder: Option<&str>) -> PathBuf {
    seed_worktree_index_in(engine, &index_root, &resolve_repo_anchor(&index_root), Some(&index_root), folder);
    index_root
}
