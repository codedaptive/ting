//! `match_cpp_call_chain`: the method a C++ chained call `inner().method` reaches on what the inner call returns.

use std::sync::LazyLock;

use resolve_cpp_using::CppDeclaredMemos;
use crate::cpp_implicit_this_method::cpp_implicit_this_method;
use crate::cpp_lacks_method::cpp_lacks_method;
use crate::cpp_method_of::cpp_method_of;
use crate::cpp_return_class::cpp_return_class;
use crate::cpp_typed_receiver_method::cpp_typed_receiver_method;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use shared_model::{Node, NodeKind};
use regex::Regex;

/// The extractor's spelling of a chained call, `<inner>().<method>` (fork `matchCppCallChain`,
/// name-matcher.ts:20846).
static CHAIN: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^(.+)\(\)\.([A-Za-z0-9_]+)$").ok());
/// An inner call on a one-name receiver, `recv.f`.
static MEMBER: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^([A-Za-z_][A-Za-z0-9_]*)\.([A-Za-z_][A-Za-z0-9_]*)$").ok());
/// An inner call by a bare name, `f`.
static BARE: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^[A-Za-z_][A-Za-z0-9_]*$").ok());

/// The method or function named by the qualified callee `inner` (`Cls::f`) that records a return type: its
/// qualified name is `inner`, ends with `::inner`, or is a `::`-suffix of `inner` (fork `lookupCalleeReturnType`,
/// name-matcher.ts:20451-20486).
fn qualified_callee(inner: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<Node> {
    let inner = inner.trim_start_matches("::");
    let name = inner.rsplit("::").next()?;
    let (longer, shorter) = (format!("::{inner}"), |q: &str| inner.ends_with(&format!("::{q}")));
    ctx.get_nodes_by_name(name).into_iter().find(|n| {
        matches!(n.kind, NodeKind::Method | NodeKind::Function)
            && n.language == r.language
            && n.return_type.as_deref().is_some_and(|t| !t.is_empty())
            && (n.qualified_name == inner || n.qualified_name.ends_with(&longer) || shorter(&n.qualified_name))
    })
}

/// The callee of the inner call `inner`: `recv.f` by the receiver's declared type, a bare `f` as the caller's
/// implicit-`this` method, `Cls::f` by `qualified_callee`.
fn inner_callee(inner: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext, memos: &CppDeclaredMemos) -> Option<Node> {
    if let Some(call) = MEMBER.as_ref()?.captures(inner) {
        return cpp_typed_receiver_method(&call[1], &call[2], r, ctx, memos, 0)?;
    }
    if BARE.as_ref()?.is_match(inner) {
        let caller = ctx.get_node_by_id(&r.from_node_id)?;
        return cpp_implicit_this_method(inner, "bare", &caller, r, ctx, memos.bases);
    }
    inner.contains("::").then(|| qualified_callee(inner, r, ctx)).flatten()
}

/// The C or C++ chained call `r`, spelled `<inner>().<method>` (fork `matchCppCallChain` and
/// `matchCppChainOnWrittenType`, name-matcher.ts:20842-20853 and 20868): the class the inner call's callee returns
/// (`cpp_return_class`) must have `method`, its own or a base's (`cpp_method_of`): an edge at 0.85 by instance method.
/// `Some(None)` when the class surely lacks it (`cpp_lacks_method`, fork name-matcher.ts:20882). None
/// (undecided) for any other name, an inner call whose callee or returned class is not found, or a class without the
/// method that may still have it through a template specialization or an unknown base.
pub(crate) fn match_cpp_call_chain(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memos: &CppDeclaredMemos,
) -> Option<Option<ResolvedRef>> {
    let chain = CHAIN.as_ref()?.captures(&r.reference_name)?;
    let callee = inner_callee(&chain[1], r, ctx, memos)?;
    let class = cpp_return_class(&callee, r, ctx, memos)?;
    match cpp_method_of(&class.qualified_name, &chain[2], r, ctx, memos.bases) {
        Some(method) => Some(Some(ResolvedRef::new(r, &method.id, 0.85, ResolvedBy::InstanceMethod))),
        None => cpp_lacks_method(&class, ctx, memos).then_some(None),
    }
}
