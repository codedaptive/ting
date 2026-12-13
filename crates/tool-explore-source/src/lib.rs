//! Byte-preserving source-span rendering, delivery proof and bounded completeness metadata.

mod bare_gap_marker;
mod centered_window_of;
mod fill_source_parts;
mod head_window_of;
mod min_window_lines;
mod number_source_lines;
mod prove_emitted_ranges;
mod render_source_range;
mod rendered_span_cost;
mod source_line_cost;
mod source_part;
mod source_view;
mod source_view_line;
mod source_view_line_count;
mod source_view_new;
mod source_view_render;
mod spine_window;
mod window_to_ceiling;

pub use bare_gap_marker::BARE_GAP_MARKER;
pub use centered_window_of::centered_window_of;
use fill_source_parts::fill_source_parts;
pub use head_window_of::head_window_of;
pub use min_window_lines::MIN_WINDOW_LINES;
pub use number_source_lines::number_source_lines;
pub use prove_emitted_ranges::prove_emitted_ranges;
pub use render_source_range::render_source_range;
pub use rendered_span_cost::rendered_span_cost;
pub use source_line_cost::source_line_cost;
pub use source_part::SourcePart;
pub use source_view::SourceView;
pub use spine_window::SPINE_WINDOW;
pub use window_to_ceiling::window_to_ceiling;
