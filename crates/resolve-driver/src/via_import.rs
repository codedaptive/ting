//! `ReferenceResolver::via_import`: the import strategy's answer.

use crate::reference_resolver::ReferenceResolver;
use resolve_visibility::gate_language_match;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;

impl ReferenceResolver<'_> {
    /// The import strategy's answer, passed through the language gate: for a Rust path, the item it names through the
    /// modules (`via_rust_path`) first.
    pub(crate) fn via_import(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        if let Some(path) = self.via_rust_path(r) {
            return gate_language_match(Some(path), r, self.ctx);
        }
        let found = self.imports?.resolve_via_import(r, self.ctx);
        gate_language_match(found, r, self.ctx)
    }
}
