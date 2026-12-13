//! Whether the receiver of a dotted Python reference is a project module the file imports.

use resolve_base_model::context::ResolutionContext;
use resolve_base_paths_import::{
    build_python_module_index, is_python_external_head, resolve_python_module, PythonModuleIndex,
};
use resolve_base_python::{python_function_module_alias, python_import_module_path, python_imports_in_scope};
use resolve_base_model::types::UnresolvedRef;

use resolve_import_scope::import_mappings_of;

/// Whether `receiver`, read at `r`, is a module of the project the file imports (fork `isPythonProjectModule`,
/// index.ts:3698-3719). False unless one of the file's import mappings has `receiver` as its local name. Then the
/// binding `r` reads decides: a function-local `import a.b as receiver` (`python_function_module_alias`) is a project
/// module when `a.b` resolves to a project file; otherwise each mapping of `receiver` still in scope
/// (`python_imports_in_scope`) names the module `python_import_module_path` gives (`pkg.mod` for `import pkg.mod
/// [as m]` and `from pkg import mod`, `.mod` for `from . import mod`), and the first that resolves answers true.
/// A module resolves as the fork's `resolveImportPath` resolves Python (import-resolver.ts:453-461): a
/// standard-library head is external first, before the module index is built; then `resolve_python_module`.
pub(crate) fn is_python_imported_project_module(
    r: &UnresolvedRef,
    receiver: &str,
    ctx: &dyn ResolutionContext,
) -> bool {
    let imports = import_mappings_of(&r.file_path, r.language, ctx);
    if !imports.iter().any(|m| m.local_name == receiver) {
        return false;
    }
    let mut index: Option<PythonModuleIndex> = None;
    let mut resolves = |specifier: &str| {
        !is_python_external_head(specifier)
            && resolve_python_module(
                specifier,
                &r.file_path,
                index.get_or_insert_with(|| build_python_module_index(ctx)),
            )
            .is_some()
    };
    if let Some(module) = python_function_module_alias(receiver, r, ctx) {
        return resolves(&module);
    }
    python_imports_in_scope(r, &imports, ctx)
        .iter()
        .filter(|m| m.local_name == receiver)
        .any(|m| resolves(&python_import_module_path(m)))
}
