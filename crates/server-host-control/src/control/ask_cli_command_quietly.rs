//! Asking the machine server to answer one CLI-only command, printing nothing of the launcher's own.

use super::cli_command_answer::cli_command_answer;
use super::ControlFailure;
use ::server_core_wire::protocol::{CliCommandAnswer, CliCommandRequest};
use std::path::Path;

/// `ask_cli_command` with the launcher's notices going nowhere: reaching, replacing or starting the server writes
/// no line on stderr. For a caller whose every output byte is read by another program, as the prompt hook's is.
pub fn ask_cli_command_quietly(
    state_dir: &Path,
    request: &CliCommandRequest,
) -> Result<CliCommandAnswer, ControlFailure> {
    cli_command_answer(state_dir, request, false)
}
