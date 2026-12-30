//! The BM25 counts the store keeps beside the nodes: each node's search tokens (`node_search_tokens`),
//! its length in `search_lengths` and its distinct terms in `search_terms`, written and deleted with the node once
//! the counts are built; the pending flag a new index starts with, under which a batch writes no counts
//! (`search_counts_pending`, `mark_search_counts_pending`, `clear_search_counts_pending`); the one build that fills
//! them and clears it (`Store::fill_search_counts`); and the reads `StatsReads` answers through
//! (`Store::search_totals`, `Store::term_document_counts`, `Store::prefix_document_counts`), each net of the files a
//! layer above shadows and refused while the flag is set.

pub(super) mod clear_search_counts_pending;
pub(super) mod count_net_of_shadowed;
pub(super) mod delete_node_search_counts;
pub(super) mod fill_search_counts;
mod layer_search_totals;
pub(super) mod mark_search_counts_pending;
pub(super) mod node_search_tokens;
pub(super) mod prefix_range;
pub(super) mod prefix_upper_bound;
pub(super) mod require_search_counts;
pub(super) mod search_counts_pending;
pub(super) mod search_counts_pending_key;
pub(super) mod search_totals;
mod store_layer_search_totals;
pub(super) mod store_prefix_document_counts;
pub(super) mod store_search_totals;
pub(super) mod store_term_document_counts;
mod store_write_layer_search_totals;
mod store_write_layer_search_totals_on;
pub(super) mod write_node_search_counts;
pub use layer_search_totals::LayerSearchTotals;
pub use node_search_tokens::node_search_tokens;
pub use search_totals::SearchTotals;
#[cfg(test)]
mod clear_search_counts_pending_tests;
#[cfg(test)]
mod count_net_of_shadowed_tests;
#[cfg(test)]
mod delete_node_search_counts_tests;
#[cfg(test)]
mod fill_search_counts_tests;
#[cfg(test)]
mod mark_search_counts_pending_tests;
#[cfg(test)]
mod node_search_tokens_tests;
#[cfg(test)]
mod prefix_range_tests;
#[cfg(test)]
mod prefix_upper_bound_tests;
#[cfg(test)]
mod require_search_counts_tests;
#[cfg(test)]
mod search_counts_pending_tests;
#[cfg(test)]
mod store_layer_search_totals_tests;
#[cfg(test)]
mod store_prefix_document_counts_tests;
#[cfg(test)]
mod store_search_totals_tests;
#[cfg(test)]
mod store_term_document_counts_tests;
#[cfg(test)]
mod store_write_layer_search_totals_tests;
#[cfg(test)]
mod write_node_search_counts_tests;
