//! `is_unresolved_js_member_call`: a TS/JS call down an untyped member chain.

use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

fn is_ident(word: &str) -> bool {
    let mut chars = word.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_' || c == '$')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
}

/// A `calls` reference of TypeScript, TSX, JavaScript or JSX named by three or more identifiers (`a.b.c()`), not rooted
/// at `this` or `window` (fork `isUnresolvedJsMemberCall`). A qualified untyped chain is source evidence, not
/// permission to infer a property's type, so importing its root does not make the root its target. Vue, Svelte and
/// Astro files are not covered: there `api.groupReports.getAll()` reaches its API client far more often than a wrong
/// namesake.
pub fn is_unresolved_js_member_call(r: &UnresolvedRef) -> bool {
    r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
        && matches!(
            r.language,
            Language::Typescript | Language::Tsx | Language::Javascript | Language::Jsx
        )
        && !r.reference_name.starts_with("this.")
        && !r.reference_name.starts_with("window.")
        && r.reference_name.split('.').count() >= 3
        && r.reference_name.split('.').all(is_ident)
}
