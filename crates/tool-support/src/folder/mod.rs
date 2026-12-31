//! Partial folders: whether the index root holds only part of the repository, how many of the repository's paths it
//! does not hold, and the texts that say so.

mod is_outside_folder;
mod is_outside_folder_in;
mod is_outside_index;
mod is_outside_index_in;
mod is_partial_folder;
mod is_partial_index;
mod jj_folder_prefixes;
mod jj_sparse_prefixes;
mod outside_folder_text;
mod partial_index_sign;
mod paths_outside_prefixes;
mod place_partial_index_sign;
mod prefixes_hold;
mod read_view;
mod revision_bytes;
mod sparse_checkout_on;
#[cfg(test)]
pub(crate) mod sparse_head_test_support;
mod sparse_hold;
mod sparse_hold_of;
mod sparse_read;
mod sparse_read_of;
mod sparse_top;
mod sparse_top_of;
mod unheld_path_counts;
mod unread;
mod view_failed;
mod view_file_bytes;
pub use is_outside_folder::is_outside_folder;
pub use is_outside_folder_in::is_outside_folder_in;
pub use is_outside_index::is_outside_index;
pub use is_outside_index_in::is_outside_index_in;
pub use is_partial_folder::is_partial_folder;
pub use is_partial_index::is_partial_index;
pub(crate) use jj_folder_prefixes::jj_folder_prefixes;
pub(crate) use jj_sparse_prefixes::jj_sparse_prefixes;
pub use outside_folder_text::outside_folder_text;
pub use partial_index_sign::PARTIAL_INDEX_SIGN;
pub(crate) use paths_outside_prefixes::paths_outside_prefixes;
pub(crate) use place_partial_index_sign::place_partial_index_sign;
pub(crate) use prefixes_hold::prefixes_hold;
pub(crate) use read_view::read_view;
pub(crate) use revision_bytes::revision_bytes;
pub(crate) use sparse_checkout_on::sparse_checkout_on;
pub use sparse_hold::SparseHold;
pub use sparse_hold_of::sparse_hold_of;
pub use sparse_read::SparseRead;
pub use sparse_read_of::sparse_read_of;
pub use sparse_top::SparseTop;
pub use sparse_top_of::sparse_top_of;
pub use unheld_path_counts::unheld_path_counts;
pub use unread::Unread;
pub use view_failed::ViewFailed;
pub use view_file_bytes::view_file_bytes;
#[cfg(test)]
mod is_outside_folder_in_tests;
#[cfg(test)]
mod jj_sparse_prefixes_tests;
#[cfg(test)]
mod outside_folder_text_tests;
#[cfg(test)]
mod partial_index_sign_tests;
#[cfg(test)]
mod paths_outside_prefixes_tests;
#[cfg(test)]
mod place_partial_index_sign_tests;
#[cfg(test)]
mod prefixes_hold_tests;
#[cfg(test)]
mod sparse_checkout_on_tests;
#[cfg(test)]
mod sparse_hold_of_tests;
#[cfg(test)]
mod sparse_read_of_tests;
#[cfg(test)]
mod sparse_top_of_tests;
#[cfg(test)]
mod read_view_tests;
#[cfg(test)]
mod view_file_bytes_tests;
