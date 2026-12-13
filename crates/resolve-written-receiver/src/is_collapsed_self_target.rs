use crate::{bare_call_receiver, is_collapsed_self_recursion};
use resolve_call_syntax::is_js_family;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};

/// A match on the caller itself for a call recorded by its bare name but written on something other than the
/// caller's own object (fork `isCollapsedNonRecursion`, `name-matcher.ts:4423-4427`, applied at :32275). In the JS
/// family a single `this.<field>` link whose field the caller's class declares with its own type is recursion and
/// keeps the caller (`is_collapsed_self_recursion`, :4429-4445, gate :4426); a JS `self` the file uses only as the
/// global object is another receiver (`globalThis.self`, :4352).
pub fn is_collapsed_self_target(found: &ResolvedRef, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    found.target_node_id == r.from_node_id
        && bare_call_receiver(r, ctx).is_some_and(|written| {
            written.receiver != "self"
                && !(is_js_family(r.language) && is_collapsed_self_recursion(&written.links, r, ctx))
        })
}
