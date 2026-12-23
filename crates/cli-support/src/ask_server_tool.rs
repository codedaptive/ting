use super::cli_data_folder;
use super::command_state_dir;
use super::open_failure_reason::open_failure_reason;
use ::server_core::fault_log::FAULT_LOG_ENV;
use ::server_host::control::{call_tool, CalledTool, ControlFailure};
use serde_json::{Map, Value};
use std::io::Write;
use std::path::Path;

pub fn ask_server_tool(
    env: &dyn Fn(&str) -> Option<String>,
    tool: &str,
    arguments: Map<String, Value>,
    start: &Path,
    err: &mut dyn Write,
) -> Result<CalledTool, ControlFailure> {
    let state = command_state_dir(env, err).map_err(ControlFailure::Failed)?;
    let mut settings = match tool {
        "search" | "callers" | "node" | "explore" => super::savings_request_env(env, err),
        _ => Default::default(),
    };
    super::forward_fresh_timeout::forward_fresh_timeout(env, &mut settings);
    let folder = cli_data_folder(env);
    let faults = super::process_fault_log(env(FAULT_LOG_ENV).as_deref(), &state);
    let called = call_tool(&state, faults.as_ref(), tool, arguments, start, folder.as_deref(), &settings)?;
    if let Some(reason) = open_failure_reason(&called.result) {
        return Err(ControlFailure::Failed(reason));
    }
    Ok(called)
}
