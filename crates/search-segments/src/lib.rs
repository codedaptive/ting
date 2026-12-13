//! Identifier segments: the fork's identifier-segments.ts. Prose normalized into the words a person uses for symbol
//! names, to look those segments up with. Not used by `searchNodes`: it feeds explore's seeding (and the prompt
//! hook's prose check). The split of names into segments is `name_segments::split_identifier_segments`.

mod extract_prose_candidates;
pub mod extract_segment_search_words;
mod nfd_base_pairs;
mod normalize_prose_word;
mod segment_lookup_variants;
pub use extract_prose_candidates::extract_prose_candidates;
pub use extract_segment_search_words::extract_segment_search_words;
pub use normalize_prose_word::normalize_prose_word;
pub use segment_lookup_variants::segment_lookup_variants;
