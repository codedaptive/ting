use super::absolute_param::absolute_param;
use super::building_queue_place::building_queue_place;
use super::first_build_result::first_build_result;
use super::cli_root::CliRoot;
use super::lineage_tool_result::lineage_tool_result;
use super::not_initialized_error::not_initialized_error;
use super::rebuild_over_finished_index::rebuild_over_finished_index;
use super::updating_guidance::updating_guidance;
use super::{CallReadiness, Session};
use crate::builder::ask_for_queued_job;
use ::server_core::anchor::{is_inside_anchor, resolve_repo_anchor, RepoAnchor};
use ::server_core::projects::folder_key;
use ::server_core::protocol::ErrorCode;
use ::shared::git::{canonical_path, resolve_path};
use ::server_core::savings::HostSavings;
use serde_json::{json, Value};
use std::path::Path;

impl Session {
    pub(super) fn cli_tool_call(
        &self,
        params: Option<&Value>,
        log: &dyn Fn(&str),
        readiness: &mut CallReadiness,
    ) -> Result<Value, (ErrorCode, String, Option<&'static str>)> {
        if !self.control_client {
            let message = "ccting/cliToolCall is only for the ccting CLI".to_string();
            return Err((ErrorCode::InvalidRequest, message, None));
        }
        let unnamed = |(code, message)| (code, message, None);
        let start = absolute_param(params, "start").map_err(unnamed)?;
        let folder = params.and_then(|params| params.get("folder")).and_then(Value::as_str);
        let updating = |root: &Path, readiness: &mut CallReadiness| {
            *readiness = CallReadiness::CatchingUp(root.to_path_buf());
            let guidance = updating_guidance(&self.engine, root, folder, false, false)
                .map_err(|message| (ErrorCode::InternalError, message, None))?;
            serde_json::to_value(guidance)
                .map_err(|e| (ErrorCode::InternalError, format!("Internal error: {e}"), None))
        };
        let picked = CliRoot::pick(&self.engine, start, false, folder);
        let timeout = params.and_then(|p| p.get("env")?.get("CCTING_FRESH_TIMEOUT_MS")?.as_str());
        let index_root = match picked.after_wait(&self.engine, folder, timeout) {
            CliRoot::Ready(root) => root,
            CliRoot::Updating(root) => return updating(&root, readiness),
            CliRoot::Building(root) => {
                *readiness = CallReadiness::Building(root.clone());
                return first_build_result(&root, building_queue_place(&self.engine, &root, folder));
            }
            CliRoot::OverCeiling(root, levels) => return Ok(lineage_tool_result(&root, levels)),
            CliRoot::Missing => return Err(not_initialized_error(start)),
        };
        let mut params = params.cloned().unwrap_or_default();
        if let Some(arguments) = params.get_mut("arguments").and_then(Value::as_object_mut) {
            arguments.entry("projectPath").or_insert_with(|| json!(index_root));
        }
        let project_path = params["arguments"].get("projectPath").and_then(Value::as_str);
        if let Some(gate) = self.engine.registry.cli_index_gate() {
            let tool = params["name"].as_str().unwrap_or_default();
            let gate_start = project_path.map(Path::new).filter(|path| path.is_absolute()).unwrap_or(&index_root);
            if gate.uncovered(tool, gate_start, &index_root, folder, &self.engine.projects) {
                return Err(not_initialized_error(gate_start));
            }
        }
        let anchor = cli_call_anchor(&index_root, &index_root, project_path);
        let key = folder_key(&index_root, folder);
        let savings = HostSavings::from_env(
            self.engine.savings_dir.clone(),
            &|name| params.get("env")?.get(name)?.as_str().map(String::from),
            Default::default(),
            &mut std::io::sink(),
        );
        log("ensure");
        let mut result = self
            .tools_call(Some(&params), Some(&anchor), Some(&index_root), folder, key.as_deref(), readiness, &savings)
            .map_err(unnamed)?;
        if self.engine.overlay_updating(&index_root, key.as_deref()) {
            if let Some(builder) = self.engine.builder.as_deref() {
                ask_for_queued_job(builder, &index_root, key.as_deref());
            }
            return updating(&index_root, readiness);
        }
        if let Some(object) = result.as_object_mut() {
            object.insert("indexRoot".into(), json!(index_root));
            object.insert("rebuildInProgress".into(), json!(rebuild_over_finished_index(&index_root, folder)));
        }
        Ok(result)
    }
}

fn cli_call_anchor(launch_dir: &Path, index_root: &Path, project_path: Option<&str>) -> RepoAnchor {
    let anchor = resolve_repo_anchor(launch_dir);
    let Some(given) = project_path else {
        return anchor;
    };
    let resolved = resolve_path(&anchor.launch_dir, Path::new(given));
    let index_anchor = RepoAnchor {
        launch_dir: anchor.launch_dir.clone(),
        root: canonical_path(index_root),
        common_dir: None,
    };
    if !is_inside_anchor(&anchor, &resolved) && is_inside_anchor(&index_anchor, &resolved) {
        return index_anchor;
    }
    anchor
}
