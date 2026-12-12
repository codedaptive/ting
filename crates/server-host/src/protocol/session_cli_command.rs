//! `Session::cli_command`: the `ccting/cliCommand` request.

use super::absolute_param::absolute_param;
use super::cli_root::CliRoot;
use super::not_initialized_error::not_initialized_error;
use super::seed_worktree_index_in::seed_worktree_index_in;
use super::Session;
use crate::builder::BuilderFreshSync;
use crate::engine::Engine;
use ::server_core::anchor::resolve_repo_anchor;
use ::server_core::projects::folder_key;
use ::server_core::protocol::building_note::building_note;
use ::server_core::protocol::{CliCommandAnswer, CliCommandCall, CliCommandRequest, ErrorCode, FreshSync};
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
            match CliRoot::pick(&self.engine, &request.start, request.start_is_root, request.folder.as_deref()) {
                CliRoot::Ready(root) => Some(root),
                CliRoot::Building(root) => return first_build_answer(&root),
                CliRoot::Missing => return Err(not_initialized_error(&request.start)),
            }
        };
        let key = folder_key(picked.as_deref().unwrap_or(&request.start), request.folder.as_deref());
        let index_root = match picked {
            Some(root) => held_root(&self.engine, root, key.as_deref()),
            None => request.start.clone(),
        };
        let fresh_sync = self.engine.builder.clone().map(|builder| BuilderFreshSync::new_in(builder, key));
        let call = CliCommandCall {
            request: &request,
            index_root,
            projects: self.engine.projects.clone(),
            fresh_sync: fresh_sync.map(|handle| Arc::new(handle) as Arc<dyn FreshSync>),
            savings: None,
        };
        serde_json::to_value(command.answer(&call))
            .map_err(|e| (ErrorCode::InternalError, format!("Internal error: {e}"), None))
    }
}

/// The answer for a command on `root`, whose first build is in progress (spec rule 39): the building note the MCP
/// tools give for that root (`building_note`), on stdout with exit code 0.
fn first_build_answer(root: &Path) -> Result<Value, (ErrorCode, String, Option<&'static str>)> {
    let answer = CliCommandAnswer { stdout: format!("{}\n", building_note(root)), stderr: String::new(), exit_code: 0 };
    serde_json::to_value(answer).map_err(|e| (ErrorCode::InternalError, format!("Internal error: {e}"), None))
}

/// `index_root`, after `engine`'s builder is asked to hold it in the folder `folder` keys, under its own repository
/// anchor (`seed_worktree_index_in`).
fn held_root(engine: &Engine, index_root: PathBuf, folder: Option<&str>) -> PathBuf {
    seed_worktree_index_in(engine, &index_root, &resolve_repo_anchor(&index_root), Some(&index_root), folder);
    index_root
}
