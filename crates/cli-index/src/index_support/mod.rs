//! Parsing and presentation, plain or in clack's frame, shared by index maintenance commands.

mod verbose_progress;
pub(crate) use verbose_progress::verbose_progress;
mod index_options;
mod parse_index_args;
mod print_index_result;
mod index_result_from_build_answer;
pub(crate) use index_result_from_build_answer::index_result_from_build_answer;
mod print_index_warnings;
use print_index_warnings::print_index_warnings;
mod print_index_errors;
use print_index_errors::print_index_errors;
mod log_style;
pub(crate) use log_style::LogStyle;
mod log_line;
pub(crate) use log_line::log_line;
mod phase_line;
pub(crate) use phase_line::phase_line;
pub(crate) use index_options::IndexOptions;
pub(crate) use parse_index_args::parse_index_args;
pub(crate) use print_index_result::print_index_result;
#[cfg(test)]
mod parse_index_args_tests;
#[cfg(test)]
mod print_index_result_tests;
#[cfg(test)]
mod index_result_from_build_answer_tests;
#[cfg(test)]
mod print_index_warnings_tests;
#[cfg(test)]
mod print_index_errors_tests;
#[cfg(test)]
mod verbose_progress_tests;
#[cfg(test)]
mod log_line_tests;
#[cfg(test)]
mod phase_line_tests;
