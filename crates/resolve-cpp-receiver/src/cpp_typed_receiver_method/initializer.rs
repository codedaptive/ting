use super::*;

/// The class an `auto` declaration's initializer gives `receiver`: a `make_unique`/`make_shared` type, the class
/// another receiver's call returns, the class a bare call to a method of the caller's class returns, or the class a
/// construction names, looked up from the declaration's holder and scope (fork `inferCppAutoInitializerType`,
/// name-matcher.ts:20692, and `resolveCppCallResultType`, :20506-20536).
pub(super) fn initializer_class(
    receiver: &str,
    decl: &CppReceiverDecl,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memos: &CppDeclaredMemos,
    depth: usize,
) -> Option<Node> {
    let init = decl.initializer.as_deref()?;
    let holder = ctx.get_node_by_id(&decl.holder_id)?;
    let class_named = |written: &str| {
        let written: String = written.split_whitespace().collect();
        cpp_class_written(&written, &holder, &decl.scope, r, ctx, memos)
    };
    if let Some(made) = MAKE.as_ref()?.captures(init) {
        return class_named(&made[1]);
    }
    if let Some(call) = MEMBER_CALL.as_ref()?.captures(init) {
        if &call[1] == receiver {
            return None;
        }
        let callee = cpp_typed_receiver_method(&call[1], &call[2], r, ctx, memos, depth + 1)??;
        return cpp_return_class(&callee, r, ctx, memos);
    }
    let written = NAME_CALL.as_ref()?.captures(init)?.get(1)?.as_str();
    match (!written.contains("::")).then(|| cpp_implicit_this_method(written, "bare", &holder, r, ctx, memos.bases)).flatten() {
        Some(callee) => cpp_return_class(&callee, r, ctx, memos),
        None => class_named(written),
    }
}
