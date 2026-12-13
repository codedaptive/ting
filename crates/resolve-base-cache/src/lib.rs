//! Bounded resolver memos and the per-thread cache of compiled expressions.
pub mod cached_regex;
mod cached_regex_segments;
mod cached_regex_segments_lookup;
pub mod lru_memo;
mod has_match;
pub use has_match::has_match;
mod owned_captures;
pub use owned_captures::owned_captures;
