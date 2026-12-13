//! Rust scope for reference resolution.

mod is_in_rust_inline_module;
mod is_rust_included_item;
mod is_rust_name_from_std;
mod is_rust_name_in_scope;
mod rust_bound_in_scope;
mod rust_line_path;
mod rust_local_use_path;
mod rust_pathed_in_scope;
mod rust_qualified_self;
mod rust_scopes_of;
mod rust_shadowing_local;

pub use is_rust_name_from_std::is_rust_name_from_std;
pub use is_rust_name_in_scope::is_rust_name_in_scope;
pub use rust_local_use_path::rust_local_use_path;
pub use rust_scopes_of::rust_scopes_of;
pub use rust_shadowing_local::rust_shadowing_local;
mod rust_variant_in_scope;
mod declares_rust_variant;
