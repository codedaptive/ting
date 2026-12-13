//! Swift module for reference resolution.

mod c99_allowed_ranges;
mod c99_non_initial_digits;
mod dir_segments;
mod in_ranges;
mod module_dir_index;
mod module_of;
mod swift_module;
mod swift_module_identity;
mod swift_module_name;

pub use module_of::ModuleOf;
pub use swift_module::swift_module;
pub use swift_module_identity::swift_module_identity;
pub use swift_module_name::swift_module_name;
