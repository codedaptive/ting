//! Launch and supervise the local server.

pub mod builder_command;
pub mod daemon_command;
mod install_liveness_watchdog;
mod install_ppid_watchdog;
mod parse_serve_args;
mod run_server_process;
pub mod serve_command;
mod serve_info_text;
mod serve_options;
mod serve_through_server;
mod serve_tty_text;
mod server_stop_backstop;
mod stop_within;
pub mod worktree_hook_command;

pub use builder_command::builder_command;
pub use daemon_command::daemon_command;
pub use install_liveness_watchdog::install_liveness_watchdog;
pub use install_ppid_watchdog::install_ppid_watchdog;
pub use parse_serve_args::parse_serve_args;
pub use run_server_process::run_server_process;
pub use serve_command::serve_command;
pub use serve_options::ServeOptions;
pub use serve_through_server::serve_through_server;
pub use stop_within::stop_within;
pub use worktree_hook_command::worktree_hook_command;

mod process_install_system;
pub use process_install_system::ProcessInstallSystem;

/// Both install and daemon allow the server ten seconds to shut down.
const SERVER_STOP_WAIT: std::time::Duration = std::time::Duration::from_secs(10);
