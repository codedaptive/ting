use super::status_tool_reads::status_tool_reads;
use super::fresh_call_bound::fresh_call_bound;
use super::head_sync_wait::head_sync_wait;
use super::index_gate_note::index_gate_note;
use super::index_gate_note_in::index_gate_note_in;
use super::mark_head_stale::mark_head_stale;
use super::revision_recorded::revision_recorded;
use ::server_core::protocol::ErrorCode;
use ::server_core::protocol::AnswerKind;
use super::{CallReadiness, Session};
use crate::builder::{ask_for_queued_job, BuilderFreshSync};
use ::server_core::protocol::SessionCall;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolResult;
use ::server_core::anchor::session_call_guard;
use ::server_core::anchor::{resolve_repo_anchor, RepoAnchor};
use ::server_core::deadline::{resolve_status_deadline, STATUS_DEADLINE_ENV};
use ::server_core::savings::SavingsSession;
use serde_json::{Map, Value};
use std::path::Path;
use std::time::Instant;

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
        id: &Value,
        received: Instant,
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
                let status = cli_index_root.is_none() && tool.answers_without_builder();
                let note = match cli_index_root {
                    Some(root) => {
                        let root_anchor = resolve_repo_anchor(root);
                        index_gate_note_in(&self.engine, &project_path, &root_anchor, Some(root), hold_folder, readiness, asks)
                    }
                    None if status => None,
                    None => index_gate_note(&self.engine, &project_path, anchor, readiness, asks),
                };
                if let Some(note) = note {
                    note
                } else {
                    let selected_root = |path: &Path| {
                        cli_index_root.map(Path::to_owned).or_else(|| {
                            self.engine.projects.select_built_root(
                                path,
                                self.engine.builder.is_some(),
                                ::server_core::anchor::server_data_folder().as_deref(),
                            )
                        })
                    };
                    let behind = self.engine.builder.as_ref().filter(|_| asks).and_then(|builder| {
                        let root = selected_root(&project_path)?;
                        head_sync_wait(
                            builder,
                            revision_recorded(&self.engine, &root, cli_folder),
                            &root,
                            hold_folder,
                            fresh_call_bound(),
                            id,
                        )
                    });
                    let reads = status.then(|| {
                        status_tool_reads(
                            &self.engine,
                            &project_path,
                            received,
                            resolve_status_deadline(std::env::var(STATUS_DEADLINE_ENV).ok().as_deref()),
                            &|path: &Path, fenced: &dyn Fn(&Path) -> bool| {
                                ::server_core::anchor::select_index_root_for_call_fenced(path, self.engine.builder.is_some(), fenced)
                            },
                        )
                    });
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
                    let session = match &reads {
                        Some(reads) => session.with_status_reads(reads),
                        None => session,
                    };
                    let mut answer = tool.call_in_session(&call, &session)
                        .map_err(|m| (ErrorCode::InternalError, format!("Internal error: {m}")))?;
                    if answer.kind == AnswerKind::StaleLayerGuidance {
                        let root = selected_root(&call.project_path).unwrap_or(call.project_path);
                        if let Some(builder) = self.engine.builder.as_deref().filter(|_| asks) {
                            ask_for_queued_job(builder, &root, hold_folder);
                        }
                        *readiness = CallReadiness::CatchingUp(root);
                    } else if let Some(detail) = behind.filter(|_| !answer.is_error) {
                        if let [item] = answer.content.as_mut_slice() {
                            mark_head_stale(&mut item.text, detail);
                        }
                    }
                    answer
                }
            }
        };
        serde_json::to_value(answer)
            .map_err(|e| (ErrorCode::InternalError, format!("Internal error: {e}")))
    }
}
