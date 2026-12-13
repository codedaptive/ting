//! Maintain the search terms and document lengths beside the index.

mod build;
use build::count_net_of_shadowed;
pub use build::{clear_search_counts_pending, delete_node_search_counts, fill_search_counts, node_search_tokens};
mod prefixes;
pub use prefixes::{prefix_document_counts, prefix_upper_bound, require_search_counts, search_counts_pending};
mod statistics;
pub use statistics::{search_totals, term_document_counts, write_node_search_counts};
