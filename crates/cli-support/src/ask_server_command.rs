use super::cli_data_folder;
use super::command_state_dir;
use ::server_core::protocol::CliCommandRequest;
use ::server_core::fault_log::FAULT_LOG_ENV;
use ::server_host::control::{ask_cli_command, ControlFailure};
use std::io::Write;

pub fn ask_server_command(
    env: &dyn Fn(&str) -> Option<String>,
    request: &CliCommandRequest,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<i32, ControlFailure> {
    let state = command_state_dir(env, err).map_err(ControlFailure::Failed)?;
    let mut request = CliCommandRequest { folder: cli_data_folder(env), ..request.clone() };
    super::forward_fresh_timeout::forward_fresh_timeout(env, &mut request.env);
    let faults = super::process_fault_log(env(FAULT_LOG_ENV).as_deref(), &state);
    let answer = ask_cli_command(&state, faults.as_ref(), &request)?;
    out.write_all(answer.stdout.as_bytes())
        .and_then(|()| out.flush())
        .and_then(|()| err.write_all(answer.stderr.as_bytes()))
        .map_err(|e| ControlFailure::Failed(e.to_string()))?;
    Ok(answer.exit_code)
}
