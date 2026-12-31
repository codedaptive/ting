//! `match_go_dotted_call_chain`: a Go call on what a package-level factory returns.

use super::lookup_callee_return_type::lookup_callee_return_type;
use super::match_dotted_call_chain::match_dotted_call_chain;
use super::split_chain_call::split_chain_call;
use crate::driver::go::GoMemo;
use crate::name_match::fuzzy::match_fuzzy;
use crate::name_match::method_on_type::resolve_method_on_type;
use crate::name_match::{match_by_exact_name, ExactNameMemo};
use crate::rust::RustMemo;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;

/// A Go chained call, `inner().method` (fork `matchDottedCallChain`'s Go branch). A dotted inner (`pkg.New().M`)
/// takes the shared factory path (`match_dotted_call_chain`). A bare inner (`New().M`) is a package-level function:
/// when it declares a return type, the method is looked up on that type at 0.85, instance-method, and a type without
/// the method gives nothing. When it declares none (typically a package-level variable holding a function value,
/// `engine().Serve`), the method is resolved by its bare name, exact name then fuzzy, and the answer stays tied to the
/// original `inner().method` reference.
pub(crate) fn match_go_dotted_call_chain(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
    rust: &RustMemo,
    exact: &ExactNameMemo,
    go: &GoMemo,
) -> Option<ResolvedRef> {
    let (inner, method) = split_chain_call(&r.reference_name)?;
    // Matches fork name-matcher.ts:21007: a factory written on a receiver takes the shared path.
    if inner.rfind('.').is_some_and(|i| i > 0) {
        return match_dotted_call_chain(r, ctx, swift);
    }
    if let Some(ret) = lookup_callee_return_type(inner, r.language, ctx) {
        return resolve_method_on_type(&ret, method, r, ctx, swift, 0.85, ResolvedBy::InstanceMethod);
    }
    // Matches fork name-matcher.ts:20974-20994: the bare method's match, tied to the original reference so the
    // stored `inner().method` row is the one resolved.
    let bare = UnresolvedRef {
        reference_name: method.to_string(),
        ..r.clone()
    };
    let mut found = match_by_exact_name(&bare, ctx, rust, exact, go)
        .or_else(|| match_fuzzy(&bare, ctx, rust, exact, go))?;
    found.original = r.clone();
    Some(found)
}
