//! `Session::cli_tool_call`: the `ccting/cliToolCall` request.

use super::absolute_param::absolute_param;
use super::cli_root::CliRoot;
use super::not_initialized_error::not_initialized_error;
use super::Session;
use ::server_core::anchor::{is_inside_anchor, resolve_repo_anchor, RepoAnchor};
use ::server_core::projects::folder_key;
use ::server_core::protocol::building_note::building_note;
use ::server_core::protocol::{ErrorCode, ToolResult};
use ::shared::git::{canonical_path, resolve_path};
use serde_json::{json, Value};
use std::path::Path;

impl Session {
    pub(super) fn cli_tool_call(
        &self,
        params: Option<&Value>,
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
            CliRoot::Building(root) => return first_build_result(&root),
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
        let mut result =
            self.tools_call(Some(&params), Some(&anchor), Some(&index_root), folder, key.as_deref()).map_err(unnamed)?;
        if let Some(object) = result.as_object_mut() {
            object.insert("indexRoot".into(), json!(index_root));
        }
        Ok(result)
    }
}

/// The result of a CLI tool call on `root`, whose first build is in progress (spec rule 39): the building note the
/// MCP tools give for that root, with `indexRoot` that root.
fn first_build_result(root: &Path) -> Result<Value, (ErrorCode, String, Option<&'static str>)> {
    let mut result = serde_json::to_value(ToolResult::text(building_note(root)))
        .map_err(|e| (ErrorCode::InternalError, format!("Internal error: {e}"), None))?;
    if let Some(object) = result.as_object_mut() {
        object.insert("indexRoot".into(), json!(root));
    }
    Ok(result)
}

/// The anchor a CLI tool call is guarded by: the repository anchor of `launch_dir`, unless `project_path`
/// (resolved against it) is outside that anchor and at or below `index_root`, as a start in a git repository
/// nested below the root is. The index is the one picked for the command (server spec rule 39), so that call is
/// anchored on `index_root` and what is below it, compared as outside git (canonical paths, no common dir). A
/// path outside both is still refused by the guard, naming the repository anchor's root.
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
