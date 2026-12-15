//! `Session::cli_command`: the `ccting/cliCommand` request.

use tool_protocol::Projects;
use super::absolute_param::absolute_param;
use super::absolute_param::first_build_root;
use super::absolute_param::not_initialized_error;
use super::seed_worktree_index_in::seed_worktree_index_in;
use super::Session;
use crate::builder::BuilderFreshSync;
use crate::engine::Engine;
use ::project_roots::{nearest_index_root_in, resolve_repo_anchor};
use ::server_core_projects::projects::folder_key;
use ::server_core_wire::protocol::building_note::building_note;
use ::tool_protocol::{CliCommandAnswer, CliCommandCall, CliCommandRequest, FreshSync};
use ::server_core_wire::protocol::ErrorCode;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::Arc;

impl Session {
    /// The `result` of `ccting/cliCommand` (a `CliCommandRequest`), or the error to reply with (code, message,
    /// and the `errorName` for `data` when the error has one): a CLI-only command answered by the server (server
    /// spec rule 39, third bullet). A session that is not the ccting CLI's control connection is refused first,
    /// invalid request ("ccting/cliCommand is only for the ccting CLI"), before any param is read. Then each
    /// of `launchDir` and `start`, in that order, must be an absolute path (`absolute_param`); params that are
    /// not a request are invalid params ("Invalid params: <why>"), and a command the registry does not hold is
    /// invalid params ("Unknown CLI command: <name>"). The server picks the index root from `start`, in the data
    /// folder the request names (`folder`, the CLI's raw `CCTING_DIR`; unset resolves per root as the CLI's
    /// would, never from the server's own environment). First, a root whose first build is in progress for
    /// `start`, so that no finished index exists there yet (`first_build_root`), answers the command with the
    /// building note the MCP tools give for that root, on stdout with exit code 0 (spec rule 39). Otherwise the
    /// root is `start` itself when `startIsRoot` (initialized there), else the nearest initialized index at or
    /// above it (`nearest_index_root_in`); no root is the error named `NOT_INITIALIZED`, naming `start`. A command
    /// that picks its own index (`picks_its_own_index`) skips both and is never answered `NOT_INITIALIZED`: it is
    /// given the root it picks (`own_index_root`), or `start` when it picks none.
    /// Every builder call works in the request's folder, keyed by `folder_key` at the root (at `start` for a command
    /// that picked none). With a builder, a picked root is held there before the command answers, anchored by the
    /// root's own repository anchor (`seed_worktree_index_in`; not asked when the root is already open and held in
    /// that folder with no rebuild fence), so a first open queues its sync (spec rule 56); a command that picked
    /// none asks no hold. The command's `CliCommandAnswer` is given the root, the engine's open-project table and,
    /// when the engine has a builder, a fresh-sync handle that holds and syncs in that folder.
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
            if let Some(root) = first_build_root(self.engine.projects.root_probe(), &request.start, request.start_is_root, request.folder.as_deref()) {
                return first_build_answer(&root);
            }
            let Some(root) = server_picked_root(self.engine.projects.root_probe(), &request) else {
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
            index_root,
            projects: self.engine.projects.clone(),
            fresh_sync: fresh_sync.map(|handle| Arc::new(handle) as Arc<dyn FreshSync>),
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
    seed_worktree_index_in(engine, &index_root, &resolve_repo_anchor(engine.projects.root_probe(), &index_root), Some(&index_root), folder);
    index_root
}

/// The root the server picks for `request`, in the data folder the request names: `start` itself when
/// `startIsRoot` and initialized in that folder there (None otherwise: no walk up); without `startIsRoot`, the
/// nearest index initialized in that folder at or above `start`, None when there is none.
fn server_picked_root(probe: &dyn root_api::RootProbe, request: &CliCommandRequest) -> Option<PathBuf> {
    let folder = request.folder.as_deref();
    if request.start_is_root {
        probe.initialized(&request.start, folder).then(|| request.start.clone())
    } else {
        nearest_index_root_in(probe, &request.start, folder)
    }
}
