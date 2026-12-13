//! Format grouped hits, omitted files and empty results.

mod format_grep_header;
mod format_grep_result;
mod grep_result_json;
mod zero_hit_note;
pub use format_grep_header::format_grep_header;
pub use format_grep_result::format_grep_result;
pub use grep_result_json::grep_result_json;
pub use zero_hit_note::zero_hit_note;
