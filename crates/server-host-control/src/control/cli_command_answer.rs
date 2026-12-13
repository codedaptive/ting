//! The one `ccting/cliCommand` request that `ask_cli_command` and `ask_cli_command_quietly` both send.

use super::control_request_with_progress::control_request;
use super::ControlFailure;
use ::server_core_wire::protocol::{CliCommandAnswer, CliCommandRequest};
use std::path::Path;

/// The id of the one request it sends.
const COMMAND_ID: &str = "cliCommand";

/// The failure when the reply's `result` is not a command answer.
const NOT_A_COMMAND_ANSWER: &str = "the Ting server's answer is not a command answer";

/// The output and exit code the machine server of `state_dir` computes for `request` (`control_request`, which
/// reaches or starts it), with the launcher's notices on stderr only when `print_notices`. Err is
/// `control_request`'s, or `Failed(NOT_A_COMMAND_ANSWER)`.
pub(super) fn cli_command_answer(
    state_dir: &Path,
    request: &CliCommandRequest,
    print_notices: bool,
) -> Result<CliCommandAnswer, ControlFailure> {
    let params = serde_json::to_value(request).map_err(|e| ControlFailure::Failed(e.to_string()))?;
    let result = control_request(state_dir, "ccting/cliCommand", COMMAND_ID, params, print_notices)?;
    serde_json::from_value(result).map_err(|_| ControlFailure::Failed(NOT_A_COMMAND_ANSWER.to_string()))
}
