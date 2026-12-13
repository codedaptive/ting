//! Rank: the fork's node search (`searchNodes`, queries.ts:1777-1907) on the store and the search sidecar.
//!
//! `search_nodes` and `search_nodes_js_limit` share `search_nodes_core`: filter-only for empty text, otherwise FTS,
//! LIKE and fuzzy in turn (`fts_candidate_page`, `like_candidates`, `fuzzy_candidate_page`), followed by the
//! `exact_name_supplement` and rescoring. `SearchBudgets` applies `sqlite_limit` or `filtered_page_limit` and the
//! final cut; `like_gate_rejects` checks the LIKE gate before its limit. FTS
//! candidates come from the sidecar and are scored with FTS5's bm25() as the fork calls it (`bm25(nodes_fts, 0, 20,
//! 5, 1, 2)`), computed from corpus statistics and a row's tokens (`fts5_bm25`, `phrase_column_instances`) rather
//! than read from an FTS5 table. The other sources read the `NodeCatalog`, the store's catalog held in memory.

mod candidate_page;
mod fts_candidate_page;
pub mod fts_candidates;
mod search_budgets;
mod search_limit;
pub mod search_nodes;
pub mod search_nodes_core;
mod search_nodes_js_limit;
mod search_options;
mod search_result;
pub mod search_results_json;
pub use fts_candidates::fts_candidates;
pub use search_limit::SearchLimit;
pub use search_nodes::search_nodes;
pub use search_nodes_core::search_nodes_core;
pub use search_nodes_js_limit::search_nodes_js_limit;
pub use search_options::SearchOptions;
pub use search_result::SearchResult;
pub use search_results_json::search_results_json;
