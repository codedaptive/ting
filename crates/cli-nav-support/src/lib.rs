//! Shared command parsing, numbers and diagnostics.

mod answer_stale_layer;
mod js_number_text;
mod js_parse_int;
mod js_slice_end;
mod nav_args;
mod nav_command_help;
mod nav_error;
mod nav_start;
mod not_initialized_text;
mod parse_nav_args;
pub mod strip_color_flags;
mod warn_rebuild_in_progress;

pub use answer_stale_layer::answer_stale_layer;
pub use js_number_text::js_number_text;
pub use js_parse_int::js_parse_int;
pub use js_slice_end::js_slice_end;
pub use nav_args::NavArgs;
pub use nav_command_help::nav_command_help;
pub use nav_error::nav_error;
pub use nav_start::nav_start;
pub use not_initialized_text::not_initialized_text;
pub use parse_nav_args::parse_nav_args;
pub use strip_color_flags::strip_color_flags;
pub use warn_rebuild_in_progress::warn_rebuild_in_progress;

#[cfg(feature = "test-support")]
mod write_empty_files;
#[cfg(feature = "test-support")]
pub use write_empty_files::write_empty_files;

#[cfg(feature = "test-support")]
mod empty_file_record;
#[cfg(feature = "test-support")]
pub use empty_file_record::empty_file_record;

#[cfg(feature = "test-support")]
mod set_index_job;
#[cfg(feature = "test-support")]
pub use set_index_job::set_index_job;
