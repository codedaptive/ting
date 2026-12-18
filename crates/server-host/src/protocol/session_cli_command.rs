use super::absolute_param::absolute_param;
use super::cli_root::CliRoot;
use super::not_initialized_error::not_initialized_error;
use super::rebuild_over_finished_index::rebuild_over_finished_index;
use super::seed_worktree_index_in::seed_worktree_index_in;
use super::Session;
use crate::builder::BuilderFreshSync;
use crate::engine::Engine;
use ::server_core::anchor::resolve_repo_anchor;
use ::server_core::projects::folder_key;
use ::server_core::protocol::building_note::building_note;
use ::server_core::protocol::{CliCommandAnswer, CliCommandCall, CliCommandRequest, ErrorCode, FreshSync, LayerState};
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
                CliRoot::Building(root) => return first_build_answer(&root),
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
            layer_state,
            rebuild_in_progress: rebuild_over_finished_index(&index_root, request.folder.as_deref()),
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
        CliRoot::Building(root) if matches!(state, Some(LayerState::Failed { .. })) => (CliRoot::Ready(root), state),
        other => (other, state),
    }
}

fn first_build_answer(root: &Path) -> Result<Value, (ErrorCode, String, Option<&'static str>)> {
    let answer = CliCommandAnswer { stdout: format!("{}\n", building_note(root)), stderr: String::new(), exit_code: 0 };
    serde_json::to_value(answer).map_err(|e| (ErrorCode::InternalError, format!("Internal error: {e}"), None))
}

fn held_root(engine: &Engine, index_root: PathBuf, folder: Option<&str>) -> PathBuf {
    seed_worktree_index_in(engine, &index_root, &resolve_repo_anchor(&index_root), Some(&index_root), folder);
    index_root
}
