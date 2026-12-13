//! Masks quoted strings and records the slashes around regex literals.

pub mod blank_string_contents;
mod is_regex_start_before;
pub use blank_string_contents::blank_string_contents;
pub use is_regex_start_before::is_regex_start_before;
