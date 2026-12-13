//! Send command and tool requests through the machine server.

mod ask_server_command;
mod ask_server_tool;

pub use ask_server_command::ask_server_command;
pub use ask_server_tool::ask_server_tool;
