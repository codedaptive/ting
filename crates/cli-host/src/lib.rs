//! Command-line server and builder startup, supervision, worktree hooks, the project registry command, install and
//! uninstall, and the CLI forms of the grep, blast, suspects, orphans and Xiu tools (symbol,
//! symbols-in, changed, references, reachable, orphaned-by, module-path, imports, inline-check and parse-check).

pub mod tool_forms;
pub mod builder_command;
mod builder_queue_empty;
mod catch_up_layers;
pub mod daemon_command;
pub mod install;
mod install_liveness_watchdog;
mod install_ppid_watchdog;
mod layer_bases;
mod parse_serve_args;
pub mod prompt_hook_command;
pub mod project_command;
mod run_server_process;
pub mod serve_command;
mod serve_builder;
mod serve_engine;
mod serve_info_text;
mod serve_options;
mod serve_through_server;
mod serve_tty_text;
mod server_stop_backstop;
mod stop_within;
pub mod worktree_hook_command;
pub use builder_command::builder_command;
pub use daemon_command::daemon_command;
pub use install::{install_command, uninstall_command, InstallEnv, InstallSystem};
pub use install_liveness_watchdog::install_liveness_watchdog;
pub use install_ppid_watchdog::install_ppid_watchdog;
pub use parse_serve_args::parse_serve_args;
pub use prompt_hook_command::prompt_hook_command;
pub use project_command::project_command;
pub use run_server_process::run_server_process;
pub use serve_command::serve_command;
pub use serve_options::ServeOptions;
pub use serve_through_server::serve_through_server;
pub use tool_forms::{grep_command, blast_command, suspects_command, orphans_command};
pub use tool_forms::{changed_command, symbol_command, symbols_in_command};
pub use stop_within::stop_within;
pub use worktree_hook_command::worktree_hook_command;
use builder_queue_empty::builder_queue_empty;
use catch_up_layers::catch_up_layers;
use layer_bases::layer_bases;
use serve_builder::serve_builder;
use serve_engine::serve_engine;
use server_stop_backstop::SERVER_STOP_BACKSTOP;
#[cfg(test)]
mod builder_command_tests;
#[cfg(test)]
mod builder_queue_empty_tests;
#[cfg(test)]
mod catch_up_layers_tests;
#[cfg(test)]
mod daemon_command_tests;
#[cfg(test)]
mod install_liveness_watchdog_tests;
#[cfg(test)]
mod install_ppid_watchdog_tests;
#[cfg(test)]
mod layer_bases_tests;
#[cfg(test)]
mod parse_serve_args_tests;
#[cfg(test)]
mod run_server_process_tests;
#[cfg(test)]
mod serve_command_tests;
#[cfg(test)]
mod serve_builder_tests;
#[cfg(test)]
mod serve_engine_tests;
#[cfg(test)]
mod serve_info_text_tests;
#[cfg(test)]
mod serve_options_tests;
#[cfg(test)]
mod serve_through_server_tests;
#[cfg(test)]
mod serve_tty_text_tests;
#[cfg(test)]
mod stop_within_tests;
#[cfg(test)]
mod worktree_hook_command_tests;
