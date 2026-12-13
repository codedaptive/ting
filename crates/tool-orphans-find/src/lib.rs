//! Classify added declarations by their callers, unresolved references and text mentions.

mod added_symbols;
mod classify;
mod find_orphans;
mod mention_check;
mod outside_count;
mod search_once;
mod unresolved_check;

pub use added_symbols::CANDIDATE_KINDS;
pub use find_orphans::find_orphans;
pub use search_once::HitLines;
pub use search_once::search_once;
