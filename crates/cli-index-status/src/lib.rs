//! Run status and answer it from the open project.

mod parse_status_args;
mod status_args;
mod status_cli_command;
mod status_command;

pub use status_cli_command::StatusCliCommand;
pub use status_command::status_command;
