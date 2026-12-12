use super::cli_data_folder;
use super::command_state_dir;
use ::server_core::protocol::CliCommandRequest;
use ::server_host::control::{ask_cli_command, ControlFailure};
use ::shared::sensitive_path::real_home;
use std::io::Write;

pub fn ask_server_command(
    env: &dyn Fn(&str) -> Option<String>,
    request: &CliCommandRequest,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<i32, ControlFailure> {
    let home = real_home();
    let state = command_state_dir(env, home.as_deref(), err).map_err(ControlFailure::Failed)?;
    let request = CliCommandRequest { folder: cli_data_folder(env), ..request.clone() };
    let answer = ask_cli_command(&state, &request)?;
    out.write_all(answer.stdout.as_bytes())
        .and_then(|()| out.flush())
        .and_then(|()| err.write_all(answer.stderr.as_bytes()))
        .map_err(|e| ControlFailure::Failed(e.to_string()))?;
    Ok(answer.exit_code)
}
