//! `JsImportResolver::resolve_path`: `resolve_import_path`, or `resolve_python_module` for Python, remembered.

use super::js_import_resolver::cache_key;
use super::js_import_resolver::JsImportResolver;
use resolve_base_model::context::ResolutionContext;
use resolve_base_modules::build_python_module_index;
use resolve_base_paths_import::resolve_import_path;
use resolve_base_modules::resolve_python_module;
use ::shared_model::Language;
use super::js_module_file::file_node_of;
use resolve_base_python::is_python_from_import_module;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use ::shared_model::EdgeKind;
use ::shared_model::ReferenceKind;

impl JsImportResolver {
    /// The project file `source`, written in `from_file`, names (see `resolve_import_path`). Python names modules, not
    /// paths: its relative and absolute specifiers alike resolve through `resolve_python_module`, over the module index
    /// built on first use (import-resolver.ts:457-461 at 4fdda779). Remembered per language, importing file and
    /// specifier: the answer depends on nothing else within a run.
    pub fn resolve_path(
        &self,
        ctx: &dyn ResolutionContext,
        source: &str,
        from_file: &str,
        language: Language,
    ) -> Option<String> {
        let key = cache_key(from_file, language, source);
        if let Some(hit) = self.paths.borrow().get(&key) {
            return hit.clone();
        }
        let resolved = if language == Language::Python {
            let index = self
                .python_modules
                .get_or_init(|| build_python_module_index(ctx));
            resolve_python_module(source, from_file, index)
        } else {
            resolve_import_path(source, from_file, language, ctx, &self.cfg)
        };
        self.paths.borrow_mut().insert(key, resolved.clone());
        resolved
    }
}

/// The fork's confidence for an import resolved to its module file.
const CONFIDENCE: f64 = 0.9;

impl JsImportResolver {
    /// Links a Python `imports` reference that carries a full module path to the `file` node of that module: a dotted
    /// name (`import a.b.c`, `from .a import x`), or the module of a `from X import`, dotted or not. A bare `import x`
    /// is left to `resolve_python_submodule_import` (fork `resolveModuleImportToFile`). `None` when the module is not
    /// in the index, is the reference's own file, or has no file node. The module index is built on first use and kept
    /// for this resolver's run.
    pub fn resolve_python_module_import(
        &self,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
    ) -> Option<ResolvedRef> {
        if r.reference_kind != ReferenceKind::Edge(EdgeKind::Imports) {
            return None;
        }
        if !r.reference_name.contains('.') && !is_python_from_import_module(r, ctx) {
            return None;
        }
        let index = self
            .python_modules
            .get_or_init(|| build_python_module_index(ctx));
        let node = resolve_python_module(&r.reference_name, &r.file_path, index)
            .filter(|file| *file != r.file_path)
            .and_then(|file| file_node_of(&file, ctx))?;
        Some(ResolvedRef::new(r, &node.id, CONFIDENCE, ResolvedBy::Import))
    }
}
