//! JavaScript string semantics for the passes ported from the fork's TypeScript: a source is its UTF-16 code units
//! (`Vec<u16>`, so every offset and length is the one JavaScript computes), scanned through `js_view`, one byte per
//! unit, with JavaScript's `\s`, `\w`, `trim` and regex reading.

pub mod blank_units;
pub mod index_of;
pub mod is_js_space;
pub mod is_line_start;
pub mod is_word;
pub mod js_regex;
pub mod js_replace_all;
pub mod js_trim;
pub mod js_trim_units;
pub mod js_view;
pub mod line_number;
pub mod line_ranges;
pub mod line_starts;
pub mod paren_group_end;
pub mod quoted_paren_close;
pub mod strip_line_comment;
pub mod word_end;
pub use blank_units::blank_units;
pub use index_of::index_of;
pub use is_js_space::is_js_space;
pub use is_line_start::is_line_start;
pub use is_word::is_word;
pub use js_regex::js_regex;
pub use js_replace_all::js_replace_all;
pub use js_trim::js_trim;
pub use js_trim_units::js_trim_units;
pub use js_view::js_view;
pub use line_number::line_number;
pub use line_ranges::line_ranges;
pub use line_starts::line_starts;
pub use paren_group_end::paren_group_end;
pub use quoted_paren_close::quoted_paren_close;
pub use strip_line_comment::strip_line_comment;
pub use word_end::word_end;
