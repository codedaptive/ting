//! Python source read for the resolvers: a file at module scope, how the code around a dotted reference binds its
//! receiver, the imports in scope at a reference, the module a function binds a name to with a local import, and the
//! helpers they share (the word character, the functions around a reference, the module an import names).

pub use resolve_base_python_scope as module_scope;
pub mod receiver_binding;
pub use resolve_base_python_text as text;


mod python_function_module_alias;
mod python_import_module_path;
mod python_module_path;
mod python_imports_in_scope;
pub use text::is_python_word_char;
pub use text::python_enclosing_functions;
pub use python_function_module_alias::python_function_module_alias;
pub use python_import_module_path::python_import_module_path;
pub use python_module_path::python_module_path;
pub use python_imports_in_scope::python_imports_in_scope;

mod is_python_from_import_module;
pub use is_python_from_import_module::is_python_from_import_module;
