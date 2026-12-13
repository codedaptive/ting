//! `resolve_method_on_pinned_type`: a method of a known type, preferring the class declared in the pinned file.

use crate::methods_of::methods_of;
use crate::resolve_method_on_type::resolve_method_on_type;
use crate::TypeSearch;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::ReferenceKind;

/// `resolve_method_on_type` with the fork's `importedFqn` file for a TS/JS type (name-matcher.ts:24793-24817): among
/// the methods declared directly on `type_name` (`type_name::method_name` or `…::type_name::method_name`, same
/// language family), those in the `pinned` file answer first; a function value needs exactly one of them. With no
/// pin, or none of those methods in the pinned file, the answer is `resolve_method_on_type`'s. The fork's
/// `tsKnownTypeCall` (:30699-30718) also walks the pinned class's supertypes (`tsMethodUpChain`) and gives no edge
/// when the whole chain is known and lacks the method; neither is ported here (the this-field path does both first,
/// `ts_known_type_call`), so an inherited method takes `resolve_method_on_type`'s order.
#[allow(clippy::too_many_arguments)]
pub fn resolve_method_on_pinned_type(
    type_name: &str,
    method_name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    search: TypeSearch<'_>,
    confidence: f64,
    by: ResolvedBy,
    pinned: Option<&str>,
) -> Option<ResolvedRef> {
    let in_pin: Vec<_> = pinned
        .map(|file| {
            methods_of(type_name, method_name, r, ctx)
                .into_iter()
                .filter(|m| m.file_path == file)
                .collect()
        })
        .unwrap_or_default();
    match in_pin.as_slice() {
        [] => resolve_method_on_type(type_name, method_name, r, ctx, search, confidence, by),
        [only] => Some(ResolvedRef::new(r, &only.id, confidence, by)),
        [first, ..] => (r.reference_kind != ReferenceKind::FunctionRef)
            .then(|| ResolvedRef::new(r, &first.id, confidence, by)),
    }
}
