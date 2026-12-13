//! Choose commands, route input and handle help.

mod cwd_route;
mod help_route;
mod help_route_type;
mod prompt_hook_in;
mod run_cwd_command;
mod run_install;
mod run_project;
mod stdin_route;
mod write_program_help;

pub use cwd_route::CwdCommand;
pub use cwd_route::cwd_route;
pub use help_route::help_route;
pub use help_route_type::HelpRoute;
pub use prompt_hook_in::prompt_hook_in;
pub use run_cwd_command::run_cwd_command;
pub use run_install::run_install;
pub use run_project::run_project;
pub use stdin_route::StdinCommand;
pub use stdin_route::stdin_route;
pub use write_program_help::write_program_help;
