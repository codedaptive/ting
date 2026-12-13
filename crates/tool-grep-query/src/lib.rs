//! Choose the index for a grep request and answer it.

mod grep_parts;
pub mod handle_grep;
mod pattern_refusal;
pub use handle_grep::handle_grep;
mod nearest;
pub use nearest::answer_from_nearest;
