//! Partial folders: whether the index root holds only part of the repository, how many of the repository's paths it
//! does not hold, and the texts that say so.

mod append_partial_index_sign;
mod is_counted_source;
mod is_outside_folder;
mod is_partial_folder;
mod is_partial_index;
mod jj_sparse_prefixes;
pub mod not_indexed_counts;
mod not_indexed_counts_add;
mod outside_folder_text;
mod partial_index_sign;
mod paths_outside_prefixes;
pub mod size_exceeded_not_indexed_count;
pub mod stored_not_indexed_counts;
mod unheld_path_counts;

pub use append_partial_index_sign::append_partial_index_sign;
use is_counted_source::is_counted_source;
pub use is_outside_folder::is_outside_folder;
pub use is_partial_folder::is_partial_folder;
pub use is_partial_index::is_partial_index;
use jj_sparse_prefixes::jj_sparse_prefixes;
pub use not_indexed_counts::NotIndexedCounts;
pub use outside_folder_text::outside_folder_text;
pub use partial_index_sign::PARTIAL_INDEX_SIGN;
use paths_outside_prefixes::paths_outside_prefixes;
pub use size_exceeded_not_indexed_count::size_exceeded_not_indexed_count;
pub use stored_not_indexed_counts::stored_not_indexed_counts;
pub use unheld_path_counts::unheld_path_counts;
