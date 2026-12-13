//! Search parent directories for the module declaration governing a file.
mod go_mod_walk_end;
pub use go_mod_walk_end::GoModWalkEnd;
mod walk_to_go_module;
pub use walk_to_go_module::walk_to_go_module;
mod go_mod_module_path;
pub use go_mod_module_path::go_mod_module_path;
