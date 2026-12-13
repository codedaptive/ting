//! Build bounded searches for whole names and rank their evidence.

mod contains_word;
mod is_ident_char;
mod mention_batches;
mod mention_pattern_bytes;
mod names_in_line;
mod ref_rank;

pub use contains_word::contains_word;
pub use is_ident_char::is_ident_char;
pub use ref_rank::ref_rank;
pub use mention_batches::mention_batches;
pub use mention_batches::mention_pattern;
pub use mention_pattern_bytes::mention_pattern_bytes;
pub use mention_pattern_bytes::MENTION_PATTERN_BYTES;
pub use mention_pattern_bytes::MENTION_SEARCH_CAP;
pub use names_in_line::names_in_line;
