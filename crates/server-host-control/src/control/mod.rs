//! The commands and project operations a client asks of the machine server.

pub mod ask_cli_command;
pub mod ask_cli_command_quietly;
pub mod call_tool;
mod cli_command_answer;
mod control_request_with_progress;
mod first_server_connection;
pub mod request_project_index;
pub mod request_project_init;
pub mod request_project_register;
pub mod request_project_release;
pub mod request_project_seed;
pub mod request_project_sync;
pub mod request_project_uninit;
pub use ask_cli_command::ask_cli_command;
pub use ask_cli_command_quietly::ask_cli_command_quietly;
pub use call_tool::call_tool;
pub use server_host_exchange::ControlFailure;
pub use request_project_index::request_project_index;
pub use request_project_init::request_project_init;
pub use request_project_register::request_project_register;
pub use request_project_release::request_project_release;
pub use request_project_seed::request_project_seed;
pub use request_project_sync::request_project_sync;
pub use request_project_uninit::request_project_uninit;
pub use server_host_launch::control::*;
