//! Apply name strategies in order, then check the chosen target once.

use crate::other_supertype_named::other_supertype_named;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{is_inheritance_ref, ResolvedRef, UnresolvedRef};
use resolve_language_api::{Decision, LanguageResolver};

mod strategies;

/// An exclusive answer skips ordinary matching, including inheritance and overload retries.
/// An unread binding instead supplies its line to the receiver search. A rejected target has no runner-up.
pub fn match_reference(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    languages: &[&dyn LanguageResolver],
    qualified: &dyn Fn() -> Option<ResolvedRef>,
    receiver: &dyn Fn(Option<&dyn LanguageResolver>, Option<usize>, bool) -> Option<ResolvedRef>,
    allowed: &dyn Fn(Option<ResolvedRef>) -> Option<ResolvedRef>,
) -> Option<ResolvedRef> {
    let language = languages.iter().copied().find(|rule| rule.languages().contains(&r.language));
    let binding = match language.map(|rule| rule.before_name(r, ctx)) {
        Some(Decision::Answer(answer)) => return allowed(answer),
        Some(Decision::Unread(line)) => Some(line),
        Some(Decision::NotApplicable) | None => None,
    };
    let candidate = qualified().or_else(|| receiver(language, binding, strategies::has_fuzzy_match(r.language)));
    let found = allowed(candidate)?;
    if found.target_node_id == r.from_node_id && is_inheritance_ref(r) {
        return other_supertype_named(r, ctx);
    }
    match language {
        Some(rule) => Some(rule.retarget(found, r, ctx)),
        None => Some(found),
    }
}
