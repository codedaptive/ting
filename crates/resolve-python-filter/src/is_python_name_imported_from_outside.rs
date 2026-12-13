//! `is_python_name_imported_from_outside`: whether a Python file takes a called name from a module outside the project.

use std::collections::HashMap;

/// Whether `from_imports`, a file's `from X import name` bindings (`python_memo_from_imports`), take `name` from an
/// absolute `X` that is not a project module (fork `isPythonNameImportedFromOutside`, `name-matcher.ts:4911-4915`):
/// `from django.shortcuts import render` makes `render()` the package's. A relative `X` is the project's.
/// `is_project_module` answers for an absolute `X` (`is_python_project_module`), and is asked only for one.
pub(crate) fn is_python_name_imported_from_outside(
    name: &str,
    from_imports: &HashMap<String, String>,
    is_project_module: impl FnOnce(&str) -> bool,
) -> bool {
    let Some(module) = from_imports.get(name) else {
        return false;
    };
    !module.starts_with('.') && !is_project_module(module)
}
