//! Arity-qualified Erlang functions.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use resolve_language_api::{LanguageResolver, Searches};
use shared_model::Language;

/// A bare Erlang function name with an explicit arity can only match that arity.
pub struct ErlangResolver;

impl LanguageResolver for ErlangResolver {
    fn languages(&self) -> &[Language] {
        &[Language::Erlang]
    }

    fn direct(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<Option<ResolvedRef>> {
        let (name, arity) = crate::erlang_arity_name(r)?;
        Some(crate::match_erlang_arity(r, name, arity, ctx))
    }

    fn receiver(&self, _: &UnresolvedRef, _: &dyn ResolutionContext, search: &Searches<'_>) -> Option<ResolvedRef> {
        (search.class)()
    }
}
