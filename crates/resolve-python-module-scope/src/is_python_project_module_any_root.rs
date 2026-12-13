//! Whether a Python module path names a project file from some import root.

use resolve_base_model::context::ResolutionContext;

use crate::is_python_project_module::is_python_project_module;

/// Whether `a.b.c` is a project module from some import root: `a.b.c`, `b.c` or `c` as `is_python_project_module`
/// reads it (fork `isPythonProjectModuleAnyRoot`, name-matcher.ts:4982-4985), for a package indexed as its own root.
pub(crate) fn is_python_project_module_any_root(module: &str, from_file: &str, ctx: &dyn ResolutionContext) -> bool {
    let parts: Vec<&str> = module.split('.').collect();
    (0..parts.len()).any(|i| is_python_project_module(&parts[i..].join("."), from_file, ctx))
}
