//! `match_scoped_call_chain`: validate the method of a Rust associated factory's returned type.

use super::lookup_callee_return_type::lookup_callee_return_type;
use super::split_chain_call::split_chain_call;
use ::resolve_base::context::ResolutionContext;
use crate::name_match::method_on_type::resolve_method_on_type;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;

/// After qualified names and before member guesses in normal matching; also the driver's scoped-only retry.
/// Arguments encode as `()` and a `Self` return as `self`; only a method on the returned type or its supertypes answers.
pub(crate) fn match_scoped_call_chain(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
) -> Option<ResolvedRef> {
    if r.language != Language::Rust {
        return None;
    }
    let (inner, method) = split_chain_call(&r.reference_name)?;
    let (factory_class, _) = inner.rsplit_once("::")?;
    let ret = lookup_callee_return_type(inner, r.language, ctx)?;
    resolve_method_on_type(
        if ret == "self" { factory_class } else { &ret },
        method,
        r,
        ctx,
        swift,
        0.85,
        ResolvedBy::InstanceMethod,
    )
}
