//! Readers of a line of source text that need no resolution context: the fork's `[\w$]` word character
//! (`is_js_word_char`), whether a name is one plain identifier (`is_plain_identifier`), and the UTF-8 byte boundary of
//! a stored UTF-16 column (`rust_byte_column`).

mod is_js_word_char;
mod is_plain_identifier;
mod rust_byte_column;
pub use is_js_word_char::is_js_word_char;
pub use is_plain_identifier::is_plain_identifier;
pub use rust_byte_column::rust_byte_column;
mod is_ascii_identifier;
pub use is_ascii_identifier::is_ascii_identifier;
pub use is_ascii_identifier::is_word_byte;
