use super::*;

/// A Python dotted call's decided answer: from `python_receiver_call` for a receiver that is one name; for one with a
/// `.` of its own, none when the driver drops the call as built-in (`is_python_built_in_dropped_call`), else what
/// `match_python_attr_call` decides. `None` leaves the call open.
pub(super) fn python_typed_receiver(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
    imports: &JsImportResolver,
) -> Option<Option<ResolvedRef>> {
    let (receiver, method, dotted) = split_method_ref(&r.reference_name)?;
    if !dotted {
        return None;
    }
    if !receiver.contains('.') {
        return python_receiver_call(receiver, method, r, ctx, swift, imports);
    }
    if resolve_python_builtins::is_python_built_in_dropped_call(r, ctx) {
        return None;
    }
    resolve_python_attributes::match_python_attr_call(receiver, method, r, ctx, &|head| {
        infer_local_receiver_type(head, r, ctx)
    })
}
