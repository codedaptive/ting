use super::first_build_answer::first_build_answer;
use super::absolute_param::absolute_param;
use super::asks_for_json::asks_for_json;
use super::cli_root::CliRoot;
use super::fresh_call_bound::fresh_call_bound;
use super::head_sync_wait::head_sync_wait;
use super::lineage_command_answer::lineage_command_answer;
use super::mark_head_stale::mark_head_stale;
use super::not_initialized_error::not_initialized_error;
use super::rebuild_over_finished_index::rebuild_over_finished_index;
use super::revision_recorded::revision_recorded;
use super::index_gate_note_in::index_gate_note_in;
use super::status_root::status_root;
use ::server_core::protocol::AnswerKind;
use super::{CallReadiness, Session};
use crate::builder::{ask_for_queued_job, BuilderFreshSync};
use crate::engine::Engine;
use ::server_core::anchor::resolve_repo_anchor;
use ::server_core::deadline::{resolve_status_deadline, Deadline, SystemClock, STATUS_DEADLINE_ENV};
use ::server_core::projects::folder_key;
use ::server_core::protocol::{CliCommandCall, CliCommandRequest, ErrorCode, FreshSync, LayerState, QueuePlace};
use ::server_core::savings::HostSavings;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;

impl Session {
    pub(super) fn cli_command(
        &self,
        params: Option<&Value>,
        received: std::time::Instant,
        readiness: &mut CallReadiness,
        id: &Value,
    ) -> Result<Value, (ErrorCode, String, Option<Value>)> {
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
        let json = || asks_for_json(&request.command, &request.args) || command.asks_for_json(&request);
        let deadline = if no_wait {
            Deadline::since(
                Arc::new(SystemClock),
                received,
                resolve_status_deadline(request.env.get(STATUS_DEADLINE_ENV).map(String::as_str)),
            )
        } else {
            Deadline::unbounded()
        };
        let mut status_registry = None;
        let (picked, (layer_state, queue_place, not_read_in_time), index_built) = if own {
            let _ = super::queue_owed_rebuild::queue_owed_rebuild(&self.engine, &request.start, request.start_is_root, request.folder.as_deref());
            let root = command.own_index_root(&request, &self.engine.projects);
            if root.as_deref().and_then(|root| self.engine.lineage_over(root)).is_some() {
                return serialize(::server_core::protocol::CliCommandAnswer::default());
            }
            (root, BuilderReads::default(), None)
        } else {
            let (picked, reads, built) = if no_wait {
                let pick = status_root(&self.engine, &request, &deadline);
                status_registry = pick.registry;
                (pick.root, pick.reads, pick.built)
            } else {
                let picked = CliRoot::pick(&self.engine, &request.start, request.start_is_root, request.folder.as_deref());
                (picked, BuilderReads::default(), None)
            };
            match picked {
                CliRoot::Ready(root) => (Some(root), reads, built),
                CliRoot::Building(root) => {
                    *readiness = CallReadiness::Building(root.clone());
                    return first_build_answer(&self.engine, &request, &root, no_wait.then_some(reads), json());
                }
                CliRoot::OverCeiling(root, levels) => {
                    return lineage_command_answer(&root, levels, json(), command.exits_zero_with_guidance());
                }
                CliRoot::Missing => return Err(missing_error(&request, no_wait, &reads.2)),
            }
        };
        let key = folder_key(picked.as_deref().unwrap_or(&request.start), request.folder.as_deref());
        let index_root = match picked {
            Some(root) if !no_wait => held_root(&self.engine, root, key.as_deref()),
            Some(root) => root,
            None => request.start.clone(),
        };
        let behind = self.engine.builder.as_ref().filter(|_| !own && !no_wait).and_then(|builder| {
            head_sync_wait(
                builder,
                revision_recorded(&self.engine, &index_root, request.folder.as_deref()),
                &index_root,
                key.as_deref(),
                fresh_call_bound(),
                id,
            )
        });
        let fresh_sync = self.engine.builder.clone().map(|builder| BuilderFreshSync::new_in(builder, key.clone()));
        let call = CliCommandCall {
            request: &request,
            deadline,
            not_read_in_time,
            layer_state,
            queue_place,
            index_built,
            status_registry,
            rebuild_in_progress: !no_wait
                && !self.engine.projects.is_fenced_in(&index_root, request.folder.as_deref())
                && rebuild_over_finished_index(&index_root, request.folder.as_deref(), || {
                    self.engine.projects.index_built_in(&index_root, request.folder.as_deref())
                }),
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
        let mut answer = command.answer_with_fault_log(&call, self.engine.fault_log.as_deref());
        if answer.kind == AnswerKind::StaleLayerGuidance {
            if let Some(builder) = self.engine.builder.as_deref().filter(|_| !no_wait) {
                ask_for_queued_job(builder, &call.index_root, key.as_deref());
            }
            *readiness = CallReadiness::CatchingUp(call.index_root.clone());
        } else if let Some(detail) = behind.filter(|_| answer.exit_code == 0) {
            mark_head_stale(&mut answer.stdout, detail);
        }
        serialize(answer)
    }
}

fn missing_error(request: &CliCommandRequest, no_wait: bool, late: &[&str]) -> (ErrorCode, String, Option<Value>) {
    let (code, message, name) = not_initialized_error(&request.start);
    let mut data = serde_json::json!({"errorName": name});
    if no_wait && late.contains(&"lineage") {
        data["notReadInTime"] = serde_json::json!(late);
    }
    (code, message, Some(data))
}

fn serialize(answer: ::server_core::protocol::CliCommandAnswer)
    -> Result<Value, (ErrorCode, String, Option<Value>)>
{
    serde_json::to_value(answer).map_err(|e| (ErrorCode::InternalError, format!("Internal error: {e}"), None))
}

pub(super) type BuilderReads = (Option<LayerState>, Option<QueuePlace>, Vec<&'static str>);

fn held_root(engine: &Engine, index_root: PathBuf, folder: Option<&str>) -> PathBuf {
    index_gate_note_in(engine, &index_root, &resolve_repo_anchor(&index_root), Some(&index_root), folder, &mut CallReadiness::Ready, false);
    index_root
}
