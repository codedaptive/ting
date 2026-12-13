//! Receiver lookup, including the boundary between a decided miss and a fallback.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use resolve_language_api::{LanguageResolver, Searches};

/// A priority decision owns the reference. An ordinary miss can still use exact scope and fuzzy matching.
pub fn match_receiver(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    resolver: Option<&dyn LanguageResolver>,
    search: &Searches<'_>,
    exact: &dyn Fn() -> Option<ResolvedRef>,
    fuzzy: &dyn Fn() -> Option<ResolvedRef>,
) -> Option<ResolvedRef> {
    if let Some(answer) = resolver.and_then(|language| language.priority(r, ctx)) {
        return answer;
    }
    let receiver = match resolver {
        Some(language) => language.receiver(r, ctx, search),
        None => (search.class)(),
    };
    receiver.or_else(|| match resolver.and_then(|language| language.scope(r, ctx)) {
        None => exact(),
        Some(ids) if ids.is_empty() => None,
        Some(ids) => exact().filter(|found| ids.contains(&found.target_node_id)),
    }).or_else(fuzzy)
}
