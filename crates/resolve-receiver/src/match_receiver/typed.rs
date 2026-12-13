use super::*;

/// A dotted call's answer from `typed_receiver_call` when it decides one, a no-target included; else
/// `match_class_method`, then the receiver-name guesses. The receiver step of CFML, CFScript and Dart, whose receiver
/// types `typed_receiver_call` reads through `infer_local_receiver_type`.
pub(super) fn typed_then_guesses(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    exact: &ExactNameMemo,
    swift: &SwiftMemo,
    imports: &JsImportResolver,
) -> Option<ResolvedRef> {
    match split_method_ref(&r.reference_name)
        .filter(|(_, _, dotted)| *dotted)
        .and_then(|(receiver, method, _)| typed_receiver_call(receiver, method, r, ctx, swift, None, None, imports))
    {
        Some(answer) => answer,
        None => match_class_method(r, ctx).or_else(|| guesses(r, ctx, exact, imports)),
    }
}

/// The Ruby receiver step: the name split by `split_ruby_method_ref`; a dotted call's answer from
/// `typed_receiver_call`, handed the resolver's Ruby memo (`exact.ruby`), when it decides one, a no-target included;
/// else the receiver-name guesses.
pub(super) fn ruby_receiver(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    exact: &ExactNameMemo,
    swift: &SwiftMemo,
    imports: &JsImportResolver,
) -> Option<ResolvedRef> {
    let (receiver, method, dotted) = split_ruby_method_ref(&r.reference_name)?;
    let typed = if dotted {
        typed_receiver_call(receiver, method, r, ctx, swift, Some(&exact.ruby), None, imports)
    } else {
        None
    };
    match typed {
        Some(answer) => answer,
        None => receiver_name_guesses(receiver, method, dotted, r, ctx, exact, imports),
    }
}

/// The Python receiver step: a name holding `().` takes `match_python_factory_chain` alone; any other takes
/// `python_typed_receiver`, and a call it leaves open `match_class_method`, then the receiver-name guesses.
pub(super) fn python_receiver(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    exact: &ExactNameMemo,
    swift: &SwiftMemo,
    imports: &JsImportResolver,
) -> Option<ResolvedRef> {
    if r.reference_name.contains("().") {
        return match_python_factory_chain(r, ctx);
    }
    match python_typed_receiver(r, ctx, swift, imports) {
        Some(answer) => answer,
        None => match_class_method(r, ctx).or_else(|| guesses(r, ctx, exact, imports)),
    }
}

/// The receiver-name guesses (`receiver_name_guesses`) for a call `split_method_ref` splits; none for one it does not.
pub(super) fn guesses(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    exact: &ExactNameMemo,
    imports: &JsImportResolver,
) -> Option<ResolvedRef> {
    let (receiver, method, dotted) = split_method_ref(&r.reference_name)?;
    receiver_name_guesses(receiver, method, dotted, r, ctx, exact, imports)
}
