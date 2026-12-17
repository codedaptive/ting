//! Rust layout for reference resolution.

mod module_path_type;
mod rust_attributes_before;
mod rust_join;
mod rust_module_dir;
mod rust_module_name;
mod rust_module_path;
mod rust_parent_dir;

pub use module_path_type::ModulePath;
pub use rust_attributes_before::rust_attributes_before;
pub use rust_join::rust_join;
pub use rust_module_dir::rust_module_dir;
pub use rust_module_name::rust_module_name;
pub use rust_parent_dir::rust_parent_dir;
pub use rust_module_path::rust_module_path;

/// Maximum number of directory levels inspected for inline module ownership.
pub const OWNER_LEVELS: usize = 4;

/// The last segment of a slash-separated path, empty after a trailing slash.
pub fn base_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}
