//! Asking the machine server to answer one CLI-only command.

use super::cli_command_answer::cli_command_answer;
use super::ControlFailure;
use ::server_core_wire::protocol::{CliCommandAnswer, CliCommandRequest};
use std::path::Path;

/// The output and exit code the machine server of `state_dir` computes for `request` (`cli_command_answer`, which
/// reaches or starts it, its notices on stderr): one `ccting/cliCommand` request. Err is `cli_command_answer`'s.
pub fn ask_cli_command(state_dir: &Path, request: &CliCommandRequest) -> Result<CliCommandAnswer, ControlFailure> {
    cli_command_answer(state_dir, request, true)
}
