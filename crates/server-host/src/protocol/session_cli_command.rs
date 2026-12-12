use super::absolute_param::absolute_param;
use super::first_build_root::first_build_root;
use super::not_initialized_error::not_initialized_error;
use super::rebuild_over_finished_index::rebuild_over_finished_index;
use super::seed_worktree_index_in::seed_worktree_index_in;
use super::Session;
use crate::builder::BuilderFreshSync;
use crate::engine::Engine;
use ::server_core::anchor::{nearest_index_root_in, resolve_repo_anchor};
use ::server_core::projects::folder_key;
use ::server_core::protocol::building_note::building_note;
use ::server_core::protocol::{CliCommandAnswer, CliCommandCall, CliCommandRequest, ErrorCode, FreshSync};
use ::store::location::is_initialized_in;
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
        let picked = if command.picks_its_own_index() {
            command.own_index_root(&request)
        } else {
            if let Some(root) = first_build_root(&request.start, request.start_is_root, request.folder.as_deref()) {
                return first_build_answer(&root);
            }
            let Some(root) = server_picked_root(&request) else {
                return Err(not_initialized_error(&request.start));
            };
            Some(root)
        };
        let key = folder_key(picked.as_deref().unwrap_or(&request.start), request.folder.as_deref());
        let index_root = match picked {
            Some(root) => held_root(&self.engine, root, key.as_deref()),
            None => request.start.clone(),
        };
        let fresh_sync = self.engine.builder.clone().map(|builder| BuilderFreshSync::new_in(builder, key));
        let call = CliCommandCall {
            request: &request,
            rebuild_in_progress: rebuild_over_finished_index(&index_root, request.folder.as_deref()),
            index_root,
            projects: self.engine.projects.clone(),
            fresh_sync: fresh_sync.map(|handle| Arc::new(handle) as Arc<dyn FreshSync>),
            savings: Some(HostSavings::from_env(
                self.engine.savings_dir.clone(),
                &|name| request.env.get(name).cloned(),
                request.env.get("HOME").filter(|home| !home.is_empty()).map(Path::new),
                Default::default(),
                &mut std::io::sink(),
            )),
        };
        serde_json::to_value(command.answer(&call))
            .map_err(|e| (ErrorCode::InternalError, format!("Internal error: {e}"), None))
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

fn server_picked_root(request: &CliCommandRequest) -> Option<PathBuf> {
    let folder = request.folder.as_deref();
    if request.start_is_root {
        is_initialized_in(&request.start, folder).then(|| request.start.clone())
    } else {
        nearest_index_root_in(&request.start, folder)
    }
}
