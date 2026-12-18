use super::absolute_param::absolute_param;
use super::building_queue_place::building_queue_place;
use super::cli_root::CliRoot;
use super::not_initialized_error::not_initialized_error;
use super::rebuild_over_finished_index::rebuild_over_finished_index;
use super::Session;
use ::server_core::anchor::{is_inside_anchor, resolve_repo_anchor, RepoAnchor};
use ::server_core::projects::folder_key;
use ::server_core::protocol::building_note::building_note;
use ::server_core::protocol::{queued_building_note, ErrorCode, ToolResult};
use ::shared::git::{canonical_path, resolve_path};
use ::server_core::savings::HostSavings;
use serde_json::{json, Value};
use std::path::Path;

impl Session {
    pub(super) fn cli_tool_call(
        &self,
        params: Option<&Value>,
        log: &dyn Fn(&str),
    ) -> Result<Value, (ErrorCode, String, Option<&'static str>)> {
        if !self.control_client {
            let message = "ccting/cliToolCall is only for the ccting CLI".to_string();
            return Err((ErrorCode::InvalidRequest, message, None));
        }
        let unnamed = |(code, message)| (code, message, None);
        let start = absolute_param(params, "start").map_err(unnamed)?;
        let folder = params.and_then(|params| params.get("folder")).and_then(Value::as_str);
        let index_root = match CliRoot::pick(&self.engine, start, false, folder) {
            CliRoot::Ready(root) => root,
            CliRoot::Building(root) => {
                return first_build_result(&root, building_queue_place(&self.engine, &root, folder));
            }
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
            .tools_call(Some(&params), Some(&anchor), Some(&index_root), folder, key.as_deref(), &savings)
            .map_err(unnamed)?;
        if let Some(object) = result.as_object_mut() {
            object.insert("indexRoot".into(), json!(index_root));
            object.insert("rebuildInProgress".into(), json!(rebuild_over_finished_index(&index_root, folder)));
        }
        Ok(result)
    }
}

pub(super) fn first_build_result(
    root: &Path,
    queue_place: Option<u32>,
) -> Result<Value, (ErrorCode, String, Option<&'static str>)> {
    let note = queue_place.map_or_else(|| building_note(root), |place| queued_building_note(root, place));
    let mut result = serde_json::to_value(ToolResult::text(note))
        .map_err(|e| (ErrorCode::InternalError, format!("Internal error: {e}"), None))?;
    if let Some(object) = result.as_object_mut() {
        object.insert("indexBuild".into(), json!(if queue_place.is_some() { "queued" } else { "building" }));
        if let Some(place) = queue_place {
            object.insert("queuePlace".into(), json!(place));
        }
        object.insert("indexRoot".into(), json!(root));
        object.insert("rebuildInProgress".into(), json!(false));
    }
    Ok(result)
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
