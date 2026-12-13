//! The scan settings and the path rules shared by git and directory walks.

mod env_index_folder;
mod root_relative_path;

pub use env_index_folder::env_index_folder;
pub use root_relative_path::root_relative_path;
