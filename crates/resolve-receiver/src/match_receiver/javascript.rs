use super::*;

/// A TypeScript, JavaScript, TSX or JSX dotted call's decided answer: `Some(None)` for a browser host global's call,
/// else what `typed_receiver_call` decides; `None` leaves the call open.
pub(super) fn js_typed_receiver(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
    imports: &JsImportResolver,
) -> Option<Option<ResolvedRef>> {
    let (receiver, method, dotted) = split_method_ref(&r.reference_name)?;
    if !dotted {
        return None;
    }
    if is_browser_host_call(receiver, r, ctx) {
        return Some(None);
    }
    typed_receiver_call(receiver, method, r, ctx, swift, None, None, imports)
}

/// Whether `r` is a call whose dotted receiver is a browser host object the file neither binds nor imports
/// (`is_browser_host_global`, fork :24479): such a call takes no receiver match.
fn is_browser_host_call(receiver: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) && is_browser_host_global(receiver, r, ctx)
}

/// The receiver step of ArkTS and of Vue, Svelte and Astro components, the object-literal languages outside
/// TypeScript, JavaScript, TSX and JSX (fork `OBJECT_LITERAL_LANGUAGES`, :15396): a dotted call on a browser host
/// object takes no receiver match (:24479; ArkTS is no JS-family language there, so it never stops here); else the
/// object-literal holder's member (`js_object_literal_call`, :25082-25086); else `match_class_method`. Unlike
/// TypeScript, JavaScript, TSX and JSX, they take no constructor receiver, typed-receiver step or receiver-name guesses.
pub(super) fn object_literal_receiver(r: &UnresolvedRef, ctx: &dyn ResolutionContext, imports: &JsImportResolver) -> Option<ResolvedRef> {
    match split_method_ref(&r.reference_name) {
        Some((receiver, _, true)) if is_browser_host_call(receiver, r, ctx) => None,
        _ => js_object_literal_call(r, ctx, imports).or_else(|| match_class_method(r, ctx)),
    }
}

/// A dotted call of a language with object literals (`is_object_literal_language`) whose receiver holds no `.`,
/// reaching the member of an object-literal holder the call can see (`match_object_path_member`); `None` for any
/// other call, and for a holder without the member (fork matchMethodCall :25082-25086).
pub(super) fn js_object_literal_call(r: &UnresolvedRef, ctx: &dyn ResolutionContext, imports: &JsImportResolver) -> Option<ResolvedRef> {
    let (receiver, method, dotted) = split_method_ref(&r.reference_name)?;
    if !dotted || receiver.contains('.') {
        return None;
    }
    match_object_path_member(receiver, method, r, ctx, imports).flatten()
}
