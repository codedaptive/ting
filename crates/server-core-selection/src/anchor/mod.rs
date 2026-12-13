//! Resolve the data folder and select an index within the repository boundary.

pub mod nearest_index_root;
pub use nearest_index_root::nearest_index_root;
pub mod nearest_index_root_in;
pub use nearest_index_root_in::nearest_index_root_in;
mod same_data_folder;
pub mod select_index_root_for_call;
pub mod select_index_root_for_call_in;
mod select_index_root_with_git;
pub mod server_data_folder;
pub use server_data_folder::server_data_folder;
pub use same_data_folder::same_data_folder;
pub use select_index_root_for_call::select_index_root_for_call;
pub use select_index_root_for_call_in::select_index_root_for_call_in;
