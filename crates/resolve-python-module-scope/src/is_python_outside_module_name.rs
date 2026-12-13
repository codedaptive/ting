//! Whether a Python file binds a name only by importing a module from outside the project.

use resolve_base_model::context::ResolutionContext;
use resolve_base_python::is_python_word_char;
use resolve_base_python::module_scope::{python_global_bindings, PythonBinding};
use shared_model::NodeKind;

use crate::is_python_project_module_any_root::is_python_project_module_any_root;
use crate::python_import_keys::python_import_keys;

/// Whether `file_path` binds `name` only by importing it from outside the project and never rebinds it at module
/// scope (fork `isPythonOutsideModuleName`, name-matcher.ts:4961-4975, without its memo): the name is ASCII word
/// characters; the file imports it at least once (`python_import_keys`); every module-scope binding of it
/// (`python_global_bindings`) is an import, and no class or function of the file has that name; and every import's
/// module (`a.b` of `a.b:*`, `a` of `a:x`) is absolute and no project file from any root
/// (`is_python_project_module_any_root`).
pub fn is_python_outside_module_name(name: &str, file_path: &str, ctx: &dyn ResolutionContext) -> bool {
    if name.is_empty() || !name.chars().all(is_python_word_char) {
        return false;
    }
    let keys = python_import_keys(name, file_path, ctx);
    if keys.is_empty()
        || python_global_bindings(name, file_path, ctx)
            .iter()
            .any(|b| !matches!(b, PythonBinding::Import { .. }))
        || ctx
            .get_nodes_in_file(file_path)
            .iter()
            .any(|n| n.name == name && matches!(n.kind, NodeKind::Class | NodeKind::Function))
    {
        return false;
    }
    keys.iter().all(|key| {
        let module = key.split(':').next().unwrap_or(key);
        !module.starts_with('.') && !is_python_project_module_any_root(module, file_path, ctx)
    })
}
