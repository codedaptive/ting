//! Merge ordered pages, visible graph rows and file statistics across a stack.

mod layered_distinct_node_names;
pub use layered_distinct_node_names::{duplicate_edges, hidden_rows, layered_distinct_node_names, HiddenRows};
mod merged_by_edge_key;
use merged_by_edge_key::merged_by_edge_key;
pub use merged_by_edge_key::merged_catalog_after;
mod merged_dominant_file;
pub use merged_dominant_file::{merged_dominant_file, merged_edges, merged_edges_with_ids, merged_node_row_ids};
mod merged_prefix_matches;
pub use merged_prefix_matches::{merged_prefix_matches, merged_substring_matches, merged_value_counts};
mod layered_page;
pub use layered_page::{layered_page, PagedRow};
mod layered_parsed_file_counts;
pub use layered_parsed_file_counts::layered_parsed_file_counts;
mod pending_in_place;
pub use pending_in_place::pending_in_place;
