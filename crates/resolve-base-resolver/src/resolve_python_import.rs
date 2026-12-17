//! `JsImportResolver::resolve_python_import`: a Python reference through its file's imports (fork `resolveViaImport`
//! for Python, import-resolver.ts:3357-3509 at 4fdda779).

use std::collections::HashSet;

use resolve_base_exports::ExportWant;
use super::js_import_resolver::JsImportResolver;
use resolve_base_model::context::ResolutionContext;
use resolve_base_python::python_imports_in_scope;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use ::shared_model::Language;

impl JsImportResolver {
    /// Resolves a Python reference in the fork's order, up to where the port stops:
    /// 1. a module import to the module's file (`resolve_python_module_import`);
    /// 2. a dotted name, through the imports its receiver means where it is read (`python_imports_in_scope`, fork
    ///    `pythonImportsInScope`, :3349-3351), to the member of the module the receiver names
    ///    (`resolve_python_module_member`); a dotted name stops here, never reaching the steps below (on a miss the
    ///    fork goes on to `resolvePythonAbsoluteModule`, :3357, and its generic import loop, neither ported);
    /// 3. a name a bare `import X` or a from-import binds, as an `imports` reference, to the module file it names
    ///    (`resolve_python_submodule_import`);
    /// 4. a name a from-import binds to the definition its module exports, through `.py` barrels (`from .impl import
    ///    foo` in a package `__init__.py`, `from .more import *` filtered by `__all__`). A bare `import X` binds a
    ///    module, no definition, and is skipped.
    pub(super) fn resolve_python_import(
        &self,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
    ) -> Option<ResolvedRef> {
        if let Some(module) = self.resolve_python_module_import(r, ctx) {
            return Some(module);
        }
        if r.reference_name.contains('.') {
            let imports =
                python_imports_in_scope(r, &self.file_imports(ctx, &r.file_path, Language::Python), ctx);
            return self.resolve_python_module_member(r, &imports, ctx);
        }
        if let Some(submodule) = self.resolve_python_submodule_import(r, ctx) {
            return Some(submodule);
        }
        for imp in self
            .file_imports(ctx, &r.file_path, Language::Python)
            .iter()
        {
            if imp.local_name != r.reference_name || imp.is_namespace {
                continue;
            }
            let Some(path) = self.resolve_path(ctx, &imp.source, &r.file_path, Language::Python)
            else {
                continue;
            };
            let want = ExportWant {
                is_default: false,
                is_namespace: false,
                exported_name: imp.exported_name.clone(),
                member_name: None,
            };
            if let Some(target) = self.find_exported_symbol(
                ctx,
                &path,
                &want,
                Language::Python,
                &mut HashSet::new(),
                0,
            ) {
                return Some(ResolvedRef::new(r, &target.id, 0.9, ResolvedBy::Import));
            }
        }
        None
    }
}
