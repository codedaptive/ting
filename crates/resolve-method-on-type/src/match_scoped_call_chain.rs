//! `match_scoped_call_chain`: validate the method of a Rust associated factory's returned type.

use crate::lookup_callee_return_type::lookup_callee_return_type;
use crate::split_chain_call::split_chain_call;
use resolve_base_model::context::ResolutionContext;
use crate::resolve_method_on_type;
use crate::TypeSearch;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;

/// After qualified names and before member guesses in normal matching; also the driver's scoped-only retry.
/// Arguments encode as `()` and a `Self` return as `self`; only a method on the returned type or its supertypes answers.
pub fn match_scoped_call_chain(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    search: TypeSearch<'_>,
) -> Option<ResolvedRef> {
    if r.language != Language::Rust {
        return None;
    }
    let (inner, method) = split_chain_call(&r.reference_name)?;
    let (factory_class, _) = inner.rsplit_once("::")?;
    let ret = lookup_callee_return_type(inner, r, ctx)?;
    resolve_method_on_type(
        if ret == "self" { factory_class } else { &ret },
        method,
        r,
        ctx,
        search,
        0.85,
        ResolvedBy::InstanceMethod,
    )
}
