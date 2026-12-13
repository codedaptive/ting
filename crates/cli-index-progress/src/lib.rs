//! Parse maintenance arguments and report index progress and results.

mod format_number;
mod index_options;
mod log_line;
mod log_style;
mod parse_index_args;
mod phase_line;
mod print_index_errors;
mod print_index_result;
mod print_index_warnings;
mod verbose_progress;

pub use format_number::format_number;
pub use index_options::IndexOptions;
pub use log_line::log_line;
pub use log_style::LogStyle;
pub use parse_index_args::parse_index_args;
pub use phase_line::phase_line;
pub use print_index_result::print_index_result;
pub use verbose_progress::verbose_progress;
