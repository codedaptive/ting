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

use tool_protocol::{CliCommandAnswer, CliCommandRequest, ToolResult};

/// The command and tool messages used by the Ting CLI.
pub type Server = cli_request_api::Server<CliCommandRequest, CliCommandAnswer, ToolResult>;
