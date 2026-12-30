//! fts-tokens, a leaf crate below `store` and `search`. `search` and `store` count with it, `store` for the
//! BM25 counts that a layered index merges.
//!
//! FTS5's `unicode61` tokenizer as the fork's `nodes_fts` table declares it (no options), so the search
//! index Ting builds holds the tokens FTS5 would. `fts_tokens` is the tokenizer; the rest are SQLite's
//! fts5_unicode2.c tables and lookups behind it (category, fold, diacritics), ported value for value.

mod fts_token;
pub mod fts_tokens;
mod is_diacritic;
mod is_token_char;
mod remove_diacritic;
mod unicode61_category;
mod unicode61_category_data;
mod unicode61_category_map;
mod unicode61_fold;
pub use fts_token::FtsToken;
pub use fts_tokens::fts_tokens;
#[cfg(test)]
mod fts_tokens_tests;
#[cfg(test)]
mod is_diacritic_tests;
#[cfg(test)]
mod is_token_char_tests;
#[cfg(test)]
mod remove_diacritic_tests;
#[cfg(test)]
mod unicode61_category_tests;
#[cfg(test)]
mod unicode61_fold_tests;
