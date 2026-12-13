//! C and C++ constructor, chain and typed receiver calls.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use resolve_cpp_using::CppDeclaredMemos;
use resolve_language_api::{LanguageResolver, Searches};
use shared_model::Language;

/// C and C++ lookups share the run's include and template caches.
pub struct CppResolver<'a>(pub CppDeclaredMemos<'a>);

impl LanguageResolver for CppResolver<'_> {
    fn languages(&self) -> &[Language] {
        &[Language::C, Language::Cpp]
    }

    fn direct(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<Option<ResolvedRef>> {
        crate::match_cpp_receiver_call(r, ctx, &self.0)
    }

    fn receiver(&self, _: &UnresolvedRef, _: &dyn ResolutionContext, search: &Searches<'_>) -> Option<ResolvedRef> {
        (search.class)()
    }
}
