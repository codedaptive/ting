//! A VB.NET member read (`Win32.SWP_NOSIZE`, `x.Normal`) and a `With` block's path call (`Me._h.Run`) are answered
//! alone first; then a Razor name through its `@using` namespaces; then frameworks precede imports and names;
//! a COBOL copybook member stops before the name match; only an empty candidate set permits the Rust scoped retry.

use resolve_gates::{higher_confidence, is_chain_call, is_unresolved_js_member_call, resolve_razor_using};
use crate::via_rust_path::match_rust_scoped_fallback;
use crate::reference_resolver::ReferenceResolver;
use ::resolve_base::import_resolver::is_cobol_copybook_ref;
use resolve_matching::gate_language_match;
use resolve_standard_methods::is_std_method_name;
use ::shared::Language;
use resolve_matching::match_reference;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;

impl ReferenceResolver<'_> {
    pub(crate) fn resolve_framework_or_ordinary(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        // A VB.NET member read means what VB.NET's scoping says its receiver is, and a `With` block's call through a
        // receiver path what the path's type has; no framework, import or name strategy guesses past either (fork
        // index.ts:1899-1908).
        if resolve_vbnet::is_vb_member_read(r) {
            return gate_language_match(resolve_vbnet::match_vb_member_read(r, self.ctx), r, self.ctx);
        }
        if resolve_vbnet::is_vb_path_call(r) {
            let answer = resolve_vbnet::match_vb_path_call(r, self.ctx, &|name| {
                is_std_method_name(Language::Vbnet, name)
            });
            return gate_language_match(answer, r, self.ctx);
        }
        // A Razor name one of the file's `@using` namespaces declares is that declaration, ahead of the frameworks
        // (fork index.ts:1955-1963).
        if let Some(found) = resolve_razor_using(r, self.ctx, &self.razor_usings) {
            return Some(found);
        }
        let framework = self.framework_candidates(r);
        if framework.finished {
            return framework.best;
        }
        // These script paths own the chain once reached, including their no-answer decisions.
        if is_unresolved_js_member_call(r) {
            return self.resolve_member_chain(r);
        }
        if is_chain_call(r) {
            return gate_language_match(
                match_reference(
                    r,
                    self.ctx,
                    &self.swift,
                    &self.rust,
                    &self.exact,
                    &self.go,
                    &self.type_imports,
                ),
                r,
                self.ctx,
            );
        }
        let imported = self.via_import(r);
        if imported
            .as_ref()
            .is_some_and(|found| found.confidence >= 0.9)
        {
            return imported;
        }
        // A copybook member is its file or nothing: a name match would link `COPY PAUTBPCB.` to a same-named data
        // item (fork index.ts:2059-2078).
        if is_cobol_copybook_ref(r) {
            return higher_confidence(framework.best, imported);
        }
        higher_confidence(
            higher_confidence(framework.best, imported),
            self.visible_name_match(r),
        )
        .or_else(|| match_rust_scoped_fallback(r, self.ctx, &self.swift))
    }
}
