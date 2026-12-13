//! Parse grep arguments and render search results.

mod grep_cli_args;
mod parse_grep_args;
mod write_grep_answer;

pub use grep_cli_args::GrepCliArgs;
pub use parse_grep_args::parse_grep_args;
pub use write_grep_answer::write_grep_answer;
