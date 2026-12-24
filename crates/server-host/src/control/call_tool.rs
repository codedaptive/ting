use super::control_request::control_request;
use super::{CalledTool, ControlFailure};
use ::server_core::protocol::{QueuedPlace, ToolResult};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use ::host_lock::fault_log::FaultLog;
use std::path::Path;

const CALL_ID: &str = "cliToolCall";

const NOT_A_TOOL_RESULT: &str = "the Ting server's answer is not a tool result";

pub fn call_tool(
    state_dir: &Path,
    faults: &dyn FaultLog,
    name: &str,
    arguments: Map<String, Value>,
    start: &Path,
    folder: Option<&str>,
    env: &BTreeMap<String, String>,
) -> Result<CalledTool, ControlFailure> {
    let mut params = json!({"name": name, "arguments": arguments, "start": start});
    if let Some(folder) = folder {
        params["folder"] = json!(folder);
    }
    if !env.is_empty() {
        params["env"] = json!(env);
    }
    let result = control_request(state_dir, faults, "ccting/cliToolCall", CALL_ID, params, true)?;
    if let (Some(Value::String(message)), None) = (result.get("message"), result.get("content")) {
        return Ok(CalledTool {
            result: ToolResult::default(),
            rebuild_in_progress: false,
            guidance: Some(message.clone()),
            building: None,
            queue_place: None,
        });
    }
    let not_a_result = || ControlFailure::Failed(NOT_A_TOOL_RESULT.to_string());
    let root = result.get("indexRoot").and_then(Value::as_str).ok_or_else(not_a_result)?;
    let rebuild_in_progress = result.get("rebuildInProgress").and_then(Value::as_bool).unwrap_or(false);
    let building = (result["indexBuild"] == "building" || result["indexBuild"] == "queued").then(|| root.into());
    let queue_place = QueuedPlace::from_json(&result);
    Ok(CalledTool {
        result: serde_json::from_value(result).map_err(|_| not_a_result())?,
        rebuild_in_progress,
        guidance: None,
        building,
        queue_place,
    })
}
