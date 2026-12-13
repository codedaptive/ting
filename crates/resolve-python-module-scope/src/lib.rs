//! Python module scope for reference resolution.

mod blank_python_strings;
mod is_python_outside_module_name;
mod is_python_outside_module_receiver;
mod is_python_project_module;
mod is_python_project_module_any_root;
mod module_aliases;
mod python_dynamic_global_write;
mod python_import_keys;
mod python_module_aliases;
mod python_module_files;
mod python_statement_text;

pub use is_python_outside_module_name::is_python_outside_module_name;
pub use is_python_outside_module_receiver::is_python_outside_module_receiver;
pub use module_aliases::ModuleAliases;
pub use python_dynamic_global_write::python_dynamic_global_write;
pub use python_import_keys::python_import_keys;
pub use python_module_aliases::python_module_aliases;
pub use python_statement_text::python_statement_text;
