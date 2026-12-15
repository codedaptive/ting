//! Send command and tool requests through the machine server.

mod ask_server_command;
mod ask_server_tool;
mod write_partial_index_sign;
mod open_failure_reason;
mod command_state_dir;
mod cli_data_folder;

pub use ask_server_command::ask_server_command;
pub use ask_server_tool::ask_server_tool;
pub use write_partial_index_sign::write_partial_index_sign;
pub use open_failure_reason::open_failure_reason;
pub use command_state_dir::command_state_dir;
pub use cli_data_folder::cli_data_folder;

use std::path::{Path, PathBuf};
use server_host_exchange::ControlFailure;
use tool_protocol::{CliCommandAnswer, CliCommandRequest, ToolResult};

/// Send a command to the server for a state directory.
pub type Command = fn(&Path, &CliCommandRequest) -> Result<CliCommandAnswer, ControlFailure>;

/// Services supplied by the program for commands that contact the machine server.
pub struct Server {
    pub command: Command,
    pub quiet: Command,
    pub tool: fn(
        &Path, &str, serde_json::Map<String, serde_json::Value>, &Path, Option<&str>,
    ) -> Result<(ToolResult, PathBuf), ControlFailure>,
    pub rebuilding: fn(&Path, Option<&str>) -> bool,
}
