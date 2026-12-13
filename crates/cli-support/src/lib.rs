//! Command-line terminal glyphs, duration formatting, program help and its layout, index commands, server settings,
//! and a command's tool call or CLI-only command through the machine server.

pub use cli_support_help::*;
pub use cli_support_terminal::*;
pub use cli_support_requests::*;
pub use cli_support_server::{
    cli_data_folder, command_state_dir, effective_home,
    write_partial_index_sign, ServeEnv, ServeMode,
};
pub use server_host::control::ControlFailure;

pub mod index_commands {
    pub use cli_support_server::resolve_project_path;
}

#[cfg(feature = "test-support")]
pub mod test_out;
