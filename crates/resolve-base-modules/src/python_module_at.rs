//! `python_module_at`: the module file at a path (import-resolver.ts:815-824).

use super::python_module_index::PythonModuleIndex;
use resolve_base_paths::join_path;

/// The module file at `base` (a project-relative path without extension), in Python's own order: a regular package
/// `base/__init__.py` beats a module `base.py`; a bare directory (a namespace portion) has no file of its own, so
/// `None`.
pub(crate) fn python_module_at(base: &str, index: &PythonModuleIndex) -> Option<String> {
    let init = join_path(base, "__init__.py");
    if index.files.contains(&init) {
        return Some(init);
    }
    let module = format!("{base}.py");
    index.files.contains(&module).then_some(module)
}
