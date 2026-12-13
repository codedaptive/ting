//! `match_cpp_receiver_call`: a C or C++ call decided by its receiver, before the name strategies.

use std::sync::LazyLock;

use resolve_cpp_using::CppDeclaredMemos;
use crate::cpp_implicit_receiver::cpp_implicit_receiver;
use crate::cpp_implicit_this_method::cpp_implicit_this_method;
use crate::cpp_typed_receiver_method::cpp_typed_receiver_method;
use crate::match_cpp_call_chain::match_cpp_call_chain;
use crate::match_cpp_constructor::match_cpp_constructor;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use shared_model::{EdgeKind, Language, Node, ReferenceKind};
use regex::Regex;

/// A call on a one-name receiver, `recv.method` (the extractor spells `->` as `.` too; fork `matchMethodCall`'s
/// receiver pattern).
static RECEIVER_CALL: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^([A-Za-z_][A-Za-z0-9_]*)(?:\.|->)([A-Za-z_~][A-Za-z0-9_]*)$").ok()
});
/// A call by a bare name.
static BARE_NAME: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^[A-Za-z_][A-Za-z0-9_]*$").ok());

/// The C or C++ call `r` as its receiver decides it, in the order the fork runs these strategies (a `T::T/<arity>`
/// construction in `resolveOneInner`, index.ts:1687; the rest in `matchReferenceInner`, name-matcher.ts:32866 and
/// 32932): a `T::T/<arity>` construction (`match_cpp_constructor`); a chained call `inner().method`, in C and C++
/// (`match_cpp_call_chain`, fork :32866); in C++ only, a call on a one-name receiver by its declared type
/// (`cpp_typed_receiver_method`, fork `matchMethodCall` :24585-24630), and a bare call with no receiver or on `this` by
/// its caller's class (`cpp_implicit_receiver`, `cpp_implicit_this_method`, fork `matchCppImplicitThisCall`). A
/// receiver or bare call's method is an edge at 0.9 by instance method (a chained call's is 0.85, a construction's 0.9
/// by qualified name). Outer None: undecided, the name strategies go on; `Some(None)`: no project target. None for any
/// reference that is not a call. A C++ `new T(…)` (kind instantiates, fork `matchCppConstruction`,
/// name-matcher.ts:32874) is not ported.
pub fn match_cpp_receiver_call(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memos: &CppDeclaredMemos,
) -> Option<Option<ResolvedRef>> {
    if r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls) {
        return None;
    }
    if let Some(constructed) = match_cpp_constructor(r, ctx) {
        return Some(constructed);
    }
    let name = r.reference_name.as_str();
    if name.contains("().") {
        return match r.language {
            Language::Cpp | Language::C => match_cpp_call_chain(r, ctx, memos),
            _ => None,
        };
    }
    if r.language != Language::Cpp {
        return None;
    }
    let edge = |method: Node| ResolvedRef::new(r, &method.id, 0.9, ResolvedBy::InstanceMethod);
    if let Some(call) = RECEIVER_CALL.as_ref()?.captures(name) {
        return cpp_typed_receiver_method(&call[1], &call[2], r, ctx, memos, 0).map(|found| found.map(edge));
    }
    if !BARE_NAME.as_ref()?.is_match(name) {
        return None;
    }
    let receiver = cpp_implicit_receiver(r, ctx)?;
    let caller = ctx.get_node_by_id(&r.from_node_id)?;
    cpp_implicit_this_method(name, receiver, &caller, r, ctx, memos.bases).map(|method| Some(edge(method)))
}
