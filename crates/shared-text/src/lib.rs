//! Text, timestamps and paths in the forms the fork uses.

pub mod iso_utc;
pub mod js_number_string;
pub mod locale_compare;
pub mod posix_normalize;
pub mod utf16_prefix;
pub use iso_utc::iso_utc;
pub use js_number_string::js_number_string;
pub use locale_compare::locale_compare;
pub use posix_normalize::posix_normalize;
pub use utf16_prefix::utf16_prefix;
mod is_ascii_identifier;
mod is_js_whitespace;
mod negative_number;
pub use is_ascii_identifier::{is_ascii_identifier, is_word_byte};
pub use is_js_whitespace::is_js_whitespace;
pub use negative_number::negative_number;

/// Borrow the strings in input order, keeping duplicates and empty values.
pub fn as_strs(ids: &[String]) -> Vec<&str> {
    ids.iter().map(String::as_str).collect()
}
mod trim_js_whitespace;
pub use trim_js_whitespace::trim_js_whitespace;
mod parse_numeric_literal;
pub use parse_numeric_literal::parse_numeric_literal;
