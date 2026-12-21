use super::seed_worktree_index::seed_worktree_index;
use super::seed_worktree_index_in::seed_worktree_index_in;
use ::server_core::protocol::ErrorCode;
use ::server_core::protocol::AnswerKind;
use super::{CallReadiness, Session};
use crate::builder::{ask_for_queued_job, BuilderFreshSync};
use ::server_core::protocol::SessionCall;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolResult;
use ::server_core::anchor::session_call_guard;
use ::server_core::anchor::{resolve_repo_anchor, RepoAnchor};
use ::server_core::savings::SavingsSession;
use serde_json::{Map, Value};
use std::path::Path;

const SESSION_ARGS: [&str; 3] = ["__cgSessionFocus", "__cgSessionTools", "_cgExploreSession"];

impl Session {
    pub(super) fn tools_call(
        &self,
        params: Option<&Value>,
        anchor: Option<&RepoAnchor>,
        cli_index_root: Option<&Path>,
        cli_folder: Option<&str>,
        hold_folder: Option<&str>,
        readiness: &mut CallReadiness,
        savings: &dyn SavingsSession,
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
        let answer = match (session_call_guard(&args, anchor), anchor) {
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
                let asks = tool.asks_for_queued_job();
                let note = match cli_index_root {
                    Some(root) => {
                        let root_anchor = resolve_repo_anchor(root);
                        seed_worktree_index_in(&self.engine, &project_path, &root_anchor, Some(root), hold_folder, readiness, asks)
                    }
                    None => seed_worktree_index(&self.engine, &project_path, anchor, readiness, asks),
                };
                match note {
                    Err(message) => ToolResult {
                        is_error: true,
                        ..ToolResult::text(message)
                    },
                    Ok(Some(note)) => ToolResult::text(note),
                    Ok(None) => {
                        let call = ToolCall {
                            project_path,
                            focus: self.focus.clone(),
                            args,
                            anchor: anchor.clone(),
                            projects: self.engine.projects.clone(),
                        };
                        let builder = self.engine.builder.clone();
                        let session = SessionCall::new(&self.session_state, builder.is_some(), &self.allowlist)
                            .with_savings(savings);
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
                        let answer = tool.call_in_session(&call, &session)
                            .map_err(|m| (ErrorCode::InternalError, format!("Internal error: {m}")))?;
                        if answer.kind == AnswerKind::StaleLayerGuidance {
                            let root = cli_index_root.map(Path::to_owned).or_else(|| {
                                ::server_core::anchor::select_index_root_for_call(&call.project_path, self.engine.builder.is_some())
                            }).unwrap_or(call.project_path);
                            if let Some(builder) = self.engine.builder.as_deref().filter(|_| asks) {
                                ask_for_queued_job(builder, &root, hold_folder);
                            }
                            *readiness = CallReadiness::CatchingUp(root);
                        }
                        answer
                    }
                }
            }
        };
        serde_json::to_value(answer)
            .map_err(|e| (ErrorCode::InternalError, format!("Internal error: {e}")))
    }
}
