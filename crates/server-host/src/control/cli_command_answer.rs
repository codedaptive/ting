use super::control_request::control_request;
use super::ControlFailure;
use ::server_core::protocol::{CliCommandAnswer, CliCommandRequest};
use ::host_lock::fault_log::FaultLog;
use std::path::Path;

const COMMAND_ID: &str = "cliCommand";

const NOT_A_COMMAND_ANSWER: &str = "the Ting server's answer is not a command answer";

pub(super) fn cli_command_answer(
    state_dir: &Path,
    faults: &dyn FaultLog,
    request: &CliCommandRequest,
    print_notices: bool,
) -> Result<CliCommandAnswer, ControlFailure> {
    let params = serde_json::to_value(request).map_err(|e| ControlFailure::Failed(e.to_string()))?;
    let result = control_request(state_dir, faults, "ccting/cliCommand", COMMAND_ID, params, print_notices)?;
    serde_json::from_value(result).map_err(|_| ControlFailure::Failed(NOT_A_COMMAND_ANSWER.to_string()))
}
