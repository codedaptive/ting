//! Render the diagnostic report as a table.

mod diagnostic_flags;
mod diagnostic_number;
mod diagnostic_range_label;
mod diagnostic_value_float;
mod diagnostic_value_integer;
mod diagnostic_value_text;
mod render_diagnostic_files;
mod render_diagnostic_header;
mod render_diagnostic_table;

use diagnostic_flags::diagnostic_flags;
use diagnostic_number::diagnostic_number;
use diagnostic_range_label::diagnostic_range_label;
use diagnostic_value_float::diagnostic_value_float;
use diagnostic_value_integer::diagnostic_value_integer;
use diagnostic_value_text::diagnostic_value_text;
use render_diagnostic_files::render_diagnostic_files;
use render_diagnostic_header::render_diagnostic_header;
pub use render_diagnostic_table::render_diagnostic_table;
