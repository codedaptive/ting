//! Recognize static project paths and record Nix file and module imports.

mod static_import_path;
pub use static_import_path::static_import_path;
mod is_static_project_path;
use is_static_project_path::is_static_project_path;
mod js_trimmed;
pub use js_trimmed::js_trimmed;
mod emit_file_import;
pub use emit_file_import::emit_file_import;
mod emit_module_list_imports;
pub use emit_module_list_imports::emit_module_list_imports;
