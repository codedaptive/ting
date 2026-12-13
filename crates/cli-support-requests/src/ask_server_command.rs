//! A CLI-only command answered by the machine server.
//!
//! Owed no unit test of its own beyond `command_state_dir_tests`: everything else it does needs a real server,
//! which the ZITs in crates/tessera/tests/cli run.

use cli_support_server::cli_data_folder;
use cli_support_server::command_state_dir;
use ::server_core::protocol::CliCommandRequest;
use ::server_host::control::{ask_cli_command, ControlFailure};
use std::io::Write;

/// Has the machine server answer `request` and prints its answer: the state dir from `env` (`command_state_dir`,
/// which also writes the ignored-`CCTING_NO_DAEMON` line on `err`), then `ask_cli_command`, which reaches or
/// starts the server, sent with its `folder` set to the data folder `env` names (`cli_data_folder`, rule 39) whatever
/// `request` carried; the answer's `stdout` is written to `out` and its `stderr` to `err`, as they are. Ok is the
/// answer's exit code. Err is `NotInitialized` when the server finds no initialized index in that folder for the
/// request's start (and no first build in progress: that is Ok, the building note on `out`), else `Failed` with the sentence the command prints before it exits 1: the bad state dir value
/// (server spec rule 43), why the server could not be reached, started or asked (rule 44), or why a write failed.
pub fn ask_server_command(
    env: &dyn Fn(&str) -> Option<String>,
    request: &CliCommandRequest,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<i32, ControlFailure> {
    let state = command_state_dir(env, err).map_err(ControlFailure::Failed)?;
    let request = CliCommandRequest { folder: cli_data_folder(env), ..request.clone() };
    let answer = ask_cli_command(&state, &request)?;
    out.write_all(answer.stdout.as_bytes())
        .and_then(|()| out.flush())
        .and_then(|()| err.write_all(answer.stderr.as_bytes()))
        .map_err(|e| ControlFailure::Failed(e.to_string()))?;
    Ok(answer.exit_code)
}
