//! `JsImportResolver::js_module_file`: the file a module reference names.

use super::js_import_resolver::JsImportResolver;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use resolve_base_paths_import::is_esm_language;
use ::shared_model::EdgeKind;
use ::shared_model::ReferenceKind;
use ::shared_model::Node;
use ::shared_model::NodeKind;

impl JsImportResolver {
    /// The file a JS/TS module reference names, the way `resolve_via_import` reads it: a path (`../lib/a`, `@/lib/x`), a
    /// scoped package a `tsconfig` path or a workspace member maps to the project, or a bare module under a `baseUrl`.
    /// `None` for any other reference, and for one that names no file of the project but its own.
    pub fn js_module_file(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<String> {
        if !is_js_path_import_ref(r) && !self.is_js_bare_module_ref(r, ctx) {
            return None;
        }
        self.resolve_path(ctx, &r.reference_name, &r.file_path, r.language)
            .filter(|file| *file != r.file_path)
    }
}

impl JsImportResolver {
    /// A JS/TS `imports` reference to the module of an import named by one bare segment: `'config'` in `import {
    /// DEFAULT_THEME_MODE } from 'config'` under `"baseUrl": "src"`. Shaped like a package, it names a file only when
    /// `resolve_path` finds one (the app's `baseUrl` or catch-all `paths`, a workspace member); a real package stays
    /// unresolved. A name some import binds locally is that binding, not the module, and resolves as one.
    pub fn is_js_bare_module_ref(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
        if r.reference_kind != ReferenceKind::Edge(EdgeKind::Imports)
            || !is_esm_language(r.language)
            || is_js_path_specifier(&r.reference_name)
        {
            return false;
        }
        let imports = self.file_imports(ctx, &r.file_path, r.language);
        imports.iter().any(|m| m.source == r.reference_name)
            && !imports.iter().any(|m| m.local_name == r.reference_name)
    }
}

/// A JS/TS `imports` reference that names a module by path, from a script or from a Vue, Svelte or Astro component's.
/// It names a FILE, not a symbol, so it skips the resolver's name-exists pre-filter: a CommonJS `require('./x')` has no
/// import node of that name to pass it.
pub fn is_js_path_import_ref(r: &UnresolvedRef) -> bool {
    r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports)
        && is_esm_language(r.language)
        && is_js_path_specifier(&r.reference_name)
}

/// A specifier written as a path: relative (`./x`, `../x`, `.`, `..`), rooted, or an alias with a folder in it (`@/lib/x`,
/// `~/x`, `$lib/x`), or a scoped package (`@excalidraw/common`), which no binding can be named and which a `tsconfig`
/// path or a workspace member can map to a project file. Not an imported binding's name or a bare package (`react`).
pub fn is_js_path_specifier(name: &str) -> bool {
    name.starts_with("./")
        || name.starts_with("../")
        || name == "."
        || name == ".."
        || (name.contains('/') && !name.chars().any(char::is_whitespace))
}

/// The `file` node among the file's nodes.
pub fn file_node_of(file: &str, ctx: &dyn ResolutionContext) -> Option<Node> {
    ctx.get_nodes_in_file(file)
        .into_iter()
        .find(|n| n.kind == NodeKind::File)
}
