//! `is_foreign_receiver_self_loop`: a by-name guess that lands on the calling method through another object.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::Node;

/// Whether the one method a by-name guess found is the calling method itself while the receiver is another object
/// (fork `isForeignReceiverSelfLoop`): `wrapped.unbind(v)` inside `unbind(v)` is not recursion. `this`, `self`, `Self`,
/// `super` and `cls` are the method's own instance; Go is left out (a Go call that gets here is on a local the
/// resolver could not type, mostly real recursion over the type's children); so is a C# extension method calling itself
/// on an element a lambda of its body receives (`is_csharp_extension_element_call`, fork name-matcher.ts:25802-25805).
pub(crate) fn is_foreign_receiver_self_loop(
    candidate: &Node,
    receiver: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    resolver: &dyn resolve_language_api::LanguageResolver,
) -> bool {
    candidate.id == r.from_node_id
        && !matches!(receiver, "this" | "self" | "Self" | "super" | "cls")
        && r.language != Language::Go
        && !resolver.recursive(candidate, receiver, r, ctx)
}
