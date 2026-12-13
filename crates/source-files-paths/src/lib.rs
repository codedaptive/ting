//! The scan settings and the path rules shared by git and directory walks.

mod env_index_folder;
mod has_git_or_index_part;
mod include_static_roots;
mod index_folder_from;
mod is_index_folder;
mod is_plain_folder_name;
mod normalize_path;
mod relative_path;
mod root_relative_path;
mod scan_config;
mod scan_config_default;
mod unique_paths;
mod unique_paths_insert;

pub use env_index_folder::env_index_folder;
pub use has_git_or_index_part::has_git_or_index_part;
pub use include_static_roots::include_static_roots;
pub use is_index_folder::is_index_folder;
pub use normalize_path::normalize_path;
pub use relative_path::relative_path;
pub use root_relative_path::root_relative_path;
pub use scan_config::ScanConfig;
pub use unique_paths::UniquePaths;
