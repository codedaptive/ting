//! A file's content as the index sees it: the text it parses and hashes (`indexed_text`), its hash (the fork's
//! `hashContent`), UTF-8 validity, and its first UTF-16 code units as an owned string (`utf16_prefix_lossy`; the
//! borrowed form is `shared::utf16_prefix`).

mod hash_content;
mod indexed_text;
mod is_valid_utf8;
mod utf16_prefix_lossy;
pub use hash_content::hash_content;
pub use indexed_text::indexed_text;
pub use is_valid_utf8::is_valid_utf8;
pub use utf16_prefix_lossy::utf16_prefix_lossy;
