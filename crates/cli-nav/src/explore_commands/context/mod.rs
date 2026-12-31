//! `context`: task context built from the tools lane's context pieces, answered in the machine server.

mod build_context_text;
mod context_answer;
mod context_args;
mod context_asks_for_json;
mod context_cli_command;
mod context_command;
mod context_options;
mod parse_context_command;
pub use context_cli_command::ContextCliCommand;
pub use context_command::context_command;
#[cfg(test)]
mod build_context_text_tests;
#[cfg(test)]
mod context_answer_tests;
#[cfg(test)]
mod context_asks_for_json_tests;
#[cfg(test)]
mod context_cli_command_tests;
#[cfg(test)]
mod context_command_tests;
#[cfg(test)]
mod context_options_tests;
