//! Forward prompt hooks and answer them from the open index.

mod prompt_hook_cli_command;
mod prompt_hook_command;
mod prompt_hook_help;

pub use prompt_hook_cli_command::PromptHookCliCommand;
pub use prompt_hook_command::prompt_hook_command;
