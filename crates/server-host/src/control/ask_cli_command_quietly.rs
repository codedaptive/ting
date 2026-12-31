use super::cli_command_answer::cli_command_answer;
use super::ControlFailure;
use ::server_core::protocol::{CliCommandAnswer, CliCommandRequest};
use ::host_lock::fault_log::FaultLog;
use std::path::Path;

pub fn ask_cli_command_quietly(
    state_dir: &Path,
    faults: &dyn FaultLog,
    request: &CliCommandRequest,
) -> Result<CliCommandAnswer, ControlFailure> {
    cli_command_answer(state_dir, faults, request, false)
}
