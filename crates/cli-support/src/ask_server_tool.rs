use super::cli_data_folder;
use super::command_state_dir;
use super::open_failure_reason::open_failure_reason;
use ::server_core::protocol::ToolResult;
use ::server_host::control::{call_tool, ControlFailure};
use ::shared::sensitive_path::real_home;
use serde_json::{Map, Value};
use std::io::Write;
use std::path::Path;

pub fn ask_server_tool(
    env: &dyn Fn(&str) -> Option<String>,
    tool: &str,
    arguments: Map<String, Value>,
    start: &Path,
    err: &mut dyn Write,
) -> Result<(ToolResult, bool), ControlFailure> {
    let home = real_home();
    let state = command_state_dir(env, home.as_deref(), err).map_err(ControlFailure::Failed)?;
    let settings = match tool {
        "search" | "callers" | "node" | "explore" => super::savings_request_env(env, home.as_deref(), err),
        _ => Default::default(),
    };
    let folder = cli_data_folder(env);
    let (result, rebuild_in_progress) = call_tool(&state, tool, arguments, start, folder.as_deref(), &settings)?;
    if let Some(reason) = open_failure_reason(&result) {
        return Err(ControlFailure::Failed(reason));
    }
    Ok((result, rebuild_in_progress))
}
