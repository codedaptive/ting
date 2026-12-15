//! `Session::tools_call`: the one dispatch of a tool call, from MCP `tools/call` or CLI `ccting/cliToolCall`.

use tool_protocol::Projects;
use super::seed_worktree_index_in::seed_worktree_index;
use super::seed_worktree_index_in::seed_worktree_index_in;
use ::server_core_wire::protocol::ErrorCode;
use super::Session;
use crate::builder::BuilderFreshSync;
use ::tool_protocol::SessionCall;
use ::tool_protocol::ToolCall;
use ::tool_protocol::ToolResult;
use ::project_roots::session_call_guard;
use ::project_roots::resolve_repo_anchor;
use ::root_api::RepoAnchor;
use serde_json::{Map, Value};
use std::path::Path;

/// The fork's internal session-argument keys. Trusted scope and state travel separately on `ToolCall` and
/// `SessionCall`; removing these keys prevents a tool from mistaking a wire value for session context.
const SESSION_ARGS: [&str; 3] = ["__cgSessionFocus", "__cgSessionTools", "_cgExploreSession"];

impl Session {
    /// The `result` of one tool call, or the JSON-RPC error to reply with: an MCP `tools/call` (`anchor` the
    /// session's own, `cli_index_root` and `cli_folder` None) or a CLI `ccting/cliToolCall` (`anchor` resolved
    /// from the request's launch directory, `cli_index_root` the index root the command picked, `cli_folder` the
    /// data folder the CLI's raw `CCTING_DIR` names, None when it had none). As the fork's
    /// `dispatchToolCall`, each step before any tool runs: a missing or blank tool name, then a name no
    /// tool is registered under exactly (`ToolRegistry::get`), are invalid params; then the call guard (required
    /// `projectPath` inside `anchor`) answers with its success-shaped text when it refuses; then a tool the
    /// session's allowlist does not let through is answered with its refusal as an error.
    /// Only then does the engine's builder gate run: for an MCP call in the server's own folder, on the root
    /// the server selects under `anchor`, where it may need ensure or lifecycle guidance; for a CLI call in the folder `hold_folder` keys (None: the server's own), on
    /// `cli_index_root` under that root's own repository anchor (spec rule 39), where it only ensures that root or
    /// steps aside and never answers with guidance;
    /// eligible cached indexes can avoid IPC after disk, rebuild and repository-boundary checks; a selected
    /// index the anchor refuses is not ensured, and the tool answers. The tool runs only if the gate has no
    /// note, with the guard's path, session scope and a borrowed `SessionCall` with opaque state, builder
    /// presence, this session's allowlist, `cli_index_root` with `cli_folder` when the root is Some and, when the
    /// engine has a builder, a fresh-sync handle that holds and syncs through it in the server's own folder (MCP)
    /// or in `hold_folder` (CLI).
    pub(super) fn tools_call(
        &self,
        params: Option<&Value>,
        anchor: Option<&RepoAnchor>,
        cli_index_root: Option<&Path>,
        cli_folder: Option<&str>,
        hold_folder: Option<&str>,
    ) -> Result<Value, (ErrorCode, String)> {
        let params = params.and_then(Value::as_object);
        let name = match params.and_then(|p| p.get("name")).and_then(Value::as_str) {
            Some(name) if !name.trim().is_empty() => name,
            _ => return Err((ErrorCode::InvalidParams, "Missing tool name".to_string())),
        };
        let Some(tool) = self.engine.registry.get(name) else {
            return Err((ErrorCode::InvalidParams, format!("Unknown tool: {name}")));
        };
        let mut args: Map<String, Value> = params
            .and_then(|p| p.get("arguments"))
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        for key in SESSION_ARGS {
            args.remove(key);
        }
        // The guard gives a path only for a call with an anchor, so `(Ok, None)` does not occur; it is
        // answered as an internal error rather than left to a panic.
        let answer = match (session_call_guard(self.engine.projects.root_probe(), &args, anchor), anchor) {
            (Err(text), _) => ToolResult::text(text),
            (Ok(_), None) => {
                let fault = "Internal error: the call guard passed a session with no anchor";
                return Err((ErrorCode::InternalError, fault.to_string()));
            }
            (Ok(_), Some(_)) if !self.allowlist.is_callable(name) => ToolResult {
                is_error: true,
                ..ToolResult::text(self.allowlist.refusal(name))
            },
            (Ok(project_path), Some(anchor)) => {
                let spelled = project_path.to_string_lossy().into_owned();
                args.insert("projectPath".to_string(), Value::String(spelled));
                let note = match cli_index_root {
                    Some(root) => {
                        let root_anchor = resolve_repo_anchor(self.engine.projects.root_probe(), root);
                        seed_worktree_index_in(&self.engine, &project_path, &root_anchor, Some(root), hold_folder)
                    }
                    None => seed_worktree_index(&self.engine, &project_path, anchor),
                };
                if let Some(note) = note {
                    ToolResult::text(note)
                } else {
                    let call = ToolCall {
                        project_path,
                        focus: self.focus.clone(),
                        args,
                        anchor: anchor.clone(),
                        projects: self.engine.projects.clone(),
                    };
                    let builder = self.engine.builder.clone();
                    let session = SessionCall::new(&self.session_state, builder.is_some(), &self.allowlist);
                    let session = match self.savings.as_deref() {
                        Some(account) => session.with_savings(account),
                        None => session,
                    };
                    let fresh_sync = builder.map(|builder| match cli_index_root {
                        Some(_) => BuilderFreshSync::new_in(builder, hold_folder.map(str::to_string)),
                        None => BuilderFreshSync::new(builder),
                    });
                    let session = match &fresh_sync {
                        Some(handle) => session.with_fresh_sync(handle),
                        None => session,
                    };
                    let session = match cli_index_root {
                        Some(root) => session.with_cli_index_root(root).with_cli_folder(cli_folder),
                        None => session,
                    };
                    tool.call_in_session(&call, &session)
                        .map_err(|m| (ErrorCode::InternalError, format!("Internal error: {m}")))?
                }
            }
        };
        serde_json::to_value(answer)
            .map_err(|e| (ErrorCode::InternalError, format!("Internal error: {e}")))
    }
}
