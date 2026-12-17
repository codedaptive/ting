//! `JsImportResolver::common_js_export`: what a file's `module.exports = ...` gives an export lookup.

use std::collections::HashSet;

use resolve_base_exports::BINDING_KINDS;
use resolve_base_exports::CommonJsDefault;
use resolve_base_exports::common_js_default_export;
use resolve_base_exports::ExportWant;
use super::js_import_resolver::JsImportResolver;
use resolve_base_exports::module_bindings_first;
use resolve_base_exports::nodes_in_file_named;
use resolve_base_model::context::ResolutionContext;
use ::shared_model::Language;
use ::shared_model::Node;

impl JsImportResolver {
    /// What `module.exports = ...` in `file` gives `want`. `= require('./lib/express')` hands the module over: the
    /// answer is that module's, when the path resolves and the module has it. `= createApplication` binds a default
    /// only: the file's nodes of that name whose kind is in `BINDING_KINDS`, earliest (by line, then column) first,
    /// through `module_bindings_first` (import-resolver.ts:4319-4329, 4340-4344 at 4fdda779).
    pub(super) fn common_js_export(
        &self,
        ctx: &dyn ResolutionContext,
        file: &str,
        want: &ExportWant,
        language: Language,
        visited: &mut HashSet<String>,
        depth: usize,
    ) -> Option<Node> {
        match common_js_default_export(file, ctx)? {
            CommonJsDefault::Source(source) => {
                let next = self.resolve_path(ctx, &source, file, language)?;
                self.find_exported_symbol(ctx, &next, want, language, visited, depth + 1)
            }
            CommonJsDefault::Name(name) if want.is_default => {
                let mut bound: Vec<Node> = nodes_in_file_named(file, &name, ctx)
                    .into_iter()
                    .filter(|n| BINDING_KINDS.contains(&n.kind))
                    .collect();
                bound.sort_by_key(|n| (n.start_line, n.start_column));
                module_bindings_first(file, bound).into_iter().next()
            }
            CommonJsDefault::Name(_) => None,
        }
    }
}
