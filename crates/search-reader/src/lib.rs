//! The reader half of the sidecar: `SearchReader`, the generation check (`refresh_view`),
//! in-memory tier snapshots (`ReaderView`, `TierIndex`), vocabulary prefix ranges, and `PhraseMatches`.

mod admit_error_text;
mod file_identity;
mod load_tier_sets;
mod match_parameters;
mod open_tier_index;
mod phrase_matches;
mod reader_busy_timeout;
mod reader_view;
mod refresh_view;
mod search_reader;
mod search_reader_expand_prefix;
mod search_reader_open;
mod search_reader_phrase_matches;
mod tier_index;
pub use phrase_matches::PhraseMatches;
pub use search_reader::SearchReader;
