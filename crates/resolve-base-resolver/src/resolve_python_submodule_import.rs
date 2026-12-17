//! `JsImportResolver::resolve_python_submodule_import`: a name a Python import binds, linked to the module file it
//! names (fork `resolveModuleImportToFile` for Python, import-resolver.ts:3916-3964 at 4fdda779).

use super::js_module_file::file_node_of;
use super::js_import_resolver::JsImportResolver;
use resolve_base_model::context::ResolutionContext;
use resolve_base_python::python_import_module_path;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::ReferenceKind;
use std::collections::HashSet;
use resolve_base_exports::ExportWant;
use resolve_base_model::types::ImportMapping;
use ::shared_model::Node;

impl JsImportResolver {
    /// Links the `imports` reference of a name a Python import binds to the file of the module it names, taking the
    /// file's mappings in order; the first that resolves wins:
    /// - a bare `import a.b` or `import a.b as x` (a namespace mapping, local name `b` or `x`) links to module `a.b`
    ///   itself, so `import pkg` reaches `pkg/__init__.py` (fork :3928-3936);
    /// - a name `from P import N` binds (`from . import certs`, `from lib import tool as t`) links to submodule `P.N`,
    ///   by the exported name so an alias still reaches the real module, unless package `P` itself binds `N`
    ///   (`python_package_binds`).
    ///
    /// `None` for a dotted name, another reference kind, or when no mapping's module has a file in the index that is
    /// not the reference's own file and has a file node.
    pub(super) fn resolve_python_submodule_import(
        &self,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
    ) -> Option<ResolvedRef> {
        if r.reference_kind != ReferenceKind::Edge(EdgeKind::Imports)
            || r.reference_name.contains('.')
        {
            return None;
        }
        for imp in self
            .file_imports(ctx, &r.file_path, Language::Python)
            .iter()
        {
            if imp.local_name != r.reference_name {
                continue;
            }
            if !imp.is_namespace && self.python_package_binds(imp, &r.file_path, ctx) {
                continue;
            }
            let module_path = python_import_module_path(imp);
            let Some(file) = self.resolve_path(ctx, &module_path, &r.file_path, Language::Python)
            else {
                continue;
            };
            if file == r.file_path {
                continue;
            }
            if let Some(node) = file_node_of(&file, ctx) {
                return Some(ResolvedRef::new(r, &node.id, 0.9, ResolvedBy::Import));
            }
        }
        None
    }
}

impl JsImportResolver {
    /// Whether `from P import N`, written in `from_file`, binds an attribute of package `P` rather than its submodule
    /// `P/N.py`: Python looks `N` up on the package first, so a def, a constant or a re-export of `N` in
    /// `P/__init__.py` wins over a submodule beside it. False for a namespace import, a `*`, a source that is no
    /// package `__init__.py`, or a package that does not export `N`. A package that re-exports a submodule under
    /// another name (`from . import real as certs`) is not seen as binding it, as in the fork.
    /// Python itself binds `certs` to `real` here.
    pub(super) fn python_package_binds(
        &self,
        imp: &ImportMapping,
        from_file: &str,
        ctx: &dyn ResolutionContext,
    ) -> bool {
        if imp.is_namespace || imp.exported_name == "*" {
            return false;
        }
        let Some(package) = self.resolve_path(ctx, &imp.source, from_file, Language::Python) else {
            return false;
        };
        if package != "__init__.py" && !package.ends_with("/__init__.py") {
            return false;
        }
        let want = ExportWant {
            is_default: false,
            is_namespace: false,
            exported_name: imp.exported_name.clone(),
            member_name: None,
        };
        self.find_exported_symbol(
            ctx,
            &package,
            &want,
            Language::Python,
            &mut HashSet::new(),
            0,
        )
        .is_some()
    }
}

impl JsImportResolver {
    /// The symbol `name` as the module at `file` binds it (fork `bound`, :3755-3765): a module-level def, never a
    /// method or a nested def, or a name the module re-exports from elsewhere (`from .impl import foo` in a package
    /// `__init__.py`).
    pub(super) fn python_bound(&self, ctx: &dyn ResolutionContext, file: &str, name: &str) -> Option<Node> {
        let want = &ExportWant {
            is_default: false,
            is_namespace: false,
            exported_name: name.to_string(),
            member_name: None,
        };
        self.find_exported_symbol(ctx, file, want, Language::Python, &mut HashSet::new(), 0)
    }
}
