//! `match_enclosing_scope_member`: the member a call names in the class it is written in (fork
//! `matchEnclosingScopeMember`, `name-matcher.ts:14251-14420`).

use std::ops::ControlFlow;

use crate::call_receiver_kind::call_receiver_kind;
use crate::is_member_owner_kind::is_member_owner_kind;
use crate::receiver_kind::ReceiverKind;
use crate::scope_search::ScopeSearch;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::Node;
use shared_model::ReferenceKind;

/// The candidate a call means as a member of the class it is written in, by the language's scoping rather than by
/// which namesake sits nearest: a receiver-less call in Java or Scala (where it means `this.m()`), or a `this.`,
/// `self.` (Python's `cls.` too) or `super.` call there and in Python, TypeScript, TSX, JavaScript and JSX (where a
/// bare call never means a member). The walk goes out from the caller's qualified-name scopes (`ScopeSearch::in_scope`):
/// the caller's own class first (a `super.` call skips it), then what it inherits, then, for a bare call only, the
/// classes and functions it is nested in. `None`, leaving the ordinary ranking, when no scope in reach declares the
/// name, or the call is not a `calls` reference to a simple name.
pub fn match_enclosing_scope_member(
    r: &UnresolvedRef,
    candidates: &[&Node],
    ctx: &dyn ResolutionContext,
) -> Option<Node> {
    if r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls) || r.reference_name.contains(['.', ':']) {
        return None;
    }
    let implicit = matches!(r.language, Language::Java | Language::Scala);
    let explicit = matches!(
        r.language,
        Language::Python | Language::Typescript | Language::Tsx | Language::Javascript | Language::Jsx
    );
    if !implicit && !explicit {
        return None;
    }
    let caller = ctx.get_node_by_id(&r.from_node_id).filter(|c| !c.qualified_name.is_empty())?;
    let receiver = call_receiver_kind(r, ctx).filter(|&k| k != ReceiverKind::Bare || implicit)?;
    let search = ScopeSearch::new(r, candidates, ctx, receiver);
    let segments: Vec<&str> = caller.qualified_name.split("::").collect();
    // A method's scopes start at its owner; a class caller (a field initializer) is its own scope.
    let start = if is_member_owner_kind(caller.kind) { segments.len() } else { segments.len() - 1 };
    match (1..=start).rev().try_for_each(|i| search.in_scope(&segments[..i].join("::"), segments[i - 1])) {
        ControlFlow::Break(found) => found.cloned(),
        ControlFlow::Continue(()) => None,
    }
}
