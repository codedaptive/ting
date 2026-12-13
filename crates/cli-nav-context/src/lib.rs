//! Build context for a task and run explore.

mod build_context_text;
mod context_answer;
mod context_args;
mod context_cli_command;
mod context_command;
mod context_options;
mod explore_command;
mod explore_handler_args;
mod parse_context_command;

pub use context_cli_command::ContextCliCommand;
pub use context_command::context_command;
pub use explore_command::explore_command;
