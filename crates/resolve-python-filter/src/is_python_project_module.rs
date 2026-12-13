//! `is_python_project_module`: whether a project file is the Python module an import names.

use std::sync::PoisonError;

use resolve_name_memo::ExactNameMemo;
use ::resolve_base::import_path::{resolve_python_module, PythonModuleIndex};

/// Whether some project file is the module `module` (`a.b`) as `from_file` imports it (fork `isPythonProjectModule`,
/// `name-matcher.ts:4918-4941`): `resolve_python_module` finds it over the project's module index. The index is made
/// by `build` (`build_python_module_index`) on the first question and kept in `memo.python` until `clear`, so one
/// resolver run builds it once; each (file, module) answer is kept there too, as the fork keys it by both.
pub(crate) fn is_python_project_module(
    module: &str,
    from_file: &str,
    memo: &ExactNameMemo,
    build: impl FnOnce() -> PythonModuleIndex,
) -> bool {
    let key = (from_file.to_owned(), module.to_owned());
    if let Some(&known) = memo.python.project_modules.lock().unwrap_or_else(PoisonError::into_inner).get(&key) {
        return known;
    }
    let mut index = memo.python.index.lock().unwrap_or_else(PoisonError::into_inner);
    let local = resolve_python_module(module, from_file, index.get_or_insert_with(build)).is_some();
    memo.python.project_modules.lock().unwrap_or_else(PoisonError::into_inner).insert(key, local);
    local
}
