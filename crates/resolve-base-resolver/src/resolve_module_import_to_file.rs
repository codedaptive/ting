//! `JsImportResolver::resolve_module_import_to_file`: a whole-module import links to the module's file.

use super::js_module_file::file_node_of;
use super::js_import_resolver::JsImportResolver;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::ReferenceKind;
use resolve_base_paths::{dir_of, join_path};
use ::shared_model::{Node, NodeKind};

impl JsImportResolver {
    /// `import * as ns from './x'` (namespace) and `import x from './x'` (default): the dependency is on the MODULE FILE.
    /// A default import binds a renamed local to whatever the module's default export is (`import articlesController
    /// from './article.controller'` for `export default router`), so the binding name can't be found as a symbol; link
    /// the file the import resolves to instead. An external module resolves to no file, so `import React from 'react'`
    /// makes no edge. A named import binds a symbol, not a module, and is left to symbol resolution.
    pub fn resolve_module_import_to_file(
        &self,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
    ) -> Option<ResolvedRef> {
        let reads_modules = matches!(
            r.language,
            Language::Typescript
                | Language::Tsx
                | Language::Javascript
                | Language::Jsx
                | Language::Arkts
        );
        if !reads_modules
            || r.reference_kind != ReferenceKind::Edge(EdgeKind::Imports)
            || r.reference_name.contains('.')
        {
            return None;
        }
        for imp in self.file_imports(ctx, &r.file_path, r.language).iter() {
            if imp.local_name != r.reference_name || !(imp.is_namespace || imp.is_default) {
                continue;
            }
            let Some(module) = self.resolve_path(ctx, &imp.source, &r.file_path, r.language) else {
                continue;
            };
            if module == r.file_path {
                continue;
            }
            if let Some(node) = file_node_of(&module, ctx) {
                return Some(ResolvedRef::new(r, &node.id, 0.9, ResolvedBy::Import));
            }
        }
        None
    }
}

/// A quoted include found beside the including file.
const SIBLING_CONFIDENCE: f64 = 0.92;
/// An include found through the import path resolver (relative, aliased or an include directory).
const RESOLVED_CONFIDENCE: f64 = 0.9;

/// The file node of `path`, looked up by its basename as the fork does.
fn file_node_at(path: &str, ctx: &dyn ResolutionContext) -> Option<Node> {
    let basename = path.rsplit('/').next().unwrap_or(path);
    ctx.get_nodes_by_name(basename)
        .into_iter()
        .find(|n| n.kind == NodeKind::File && n.file_path == path)
}

impl JsImportResolver {
    /// The file a C or C++ `imports` reference (an `#include` path) names, as a file-to-file link. A header beside the
    /// including file comes first, as a quoted include is searched (0.92): it keeps a same-named header elsewhere, on
    /// another platform or in an include directory, from taking the local one's dependents. Else the path resolves as
    /// `resolve_import_path` reads it (0.9). `None` when the file found has no file node, or nothing is found.
    pub(super) fn resolve_c_include(
        &self,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
    ) -> Option<ResolvedRef> {
        let sibling = join_path(dir_of(&r.file_path), &r.reference_name);
        if let Some(node) = file_node_at(&sibling, ctx) {
            return Some(ResolvedRef::new(r, &node.id, SIBLING_CONFIDENCE, ResolvedBy::Import));
        }
        let resolved = self.resolve_path(ctx, &r.reference_name, &r.file_path, r.language)?;
        let node = file_node_at(&resolved, ctx)?;
        Some(ResolvedRef::new(r, &node.id, RESOLVED_CONFIDENCE, ResolvedBy::Import))
    }
}
