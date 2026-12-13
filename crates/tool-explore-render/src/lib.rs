//! Render each funded file and keep the ranges its source proves.

mod build_whole_source;
mod finish_file_section;
mod prepare_file_section;
mod render_explore_files;
mod restore_suppressed_source;
mod section_text;

use build_whole_source::build_whole_source;
use finish_file_section::finish_file_section;
use prepare_file_section::prepare_file_section;
pub use render_explore_files::render_explore_files;
use restore_suppressed_source::restore_suppressed_source;
use section_text::section_text;
