//! `rust_lent_call`: lending is not Deref; NonNull exposes its pointee only through as_ref/as_mut.

use resolve_rust_calls::rust_methods_named;
use resolve_rust_calls::rust_pick_method;
use resolve_rust_calls::rust_through_wrapper;
use resolve_rust_dispatch::rust_typed_method_call;
use resolve_rust_context::is_rust_trait_impl_method;
use resolve_rust_types::rust_generic_bounds;
use resolve_rust_type_lookup::rust_is_std_type;
use resolve_rust_types::rust_path_head;
use resolve_rust_types::rust_read_type;
use resolve_rust_type_lookup::rust_type_lookup;
use resolve_rust_type_lookup::rust_type_text_at;
use resolve_rust_type_lookup::RustCallResult;
use resolve_rust_types::RustWrittenType;
use resolve_rust_context::RustCx;
use ::resolve_base::types::UnresolvedRef;

pub(crate) fn rust_lent_call(
    mut written: RustWrittenType,
    tried: bool,
    r: &UnresolvedRef,
    cx: RustCx,
) -> RustCallResult {
    let text = written
        .text
        .trim_start_matches('&')
        .trim_start()
        .trim_start_matches("mut ");
    let Some((_, owner, args)) = rust_path_head(text) else {
        return RustCallResult::NotApplicable;
    };
    if !rust_type_lookup(&owner, &[], &written.file, written.at, r, cx)
        .0
        .is_empty()
    {
        return RustCallResult::NotApplicable;
    }
    if let Some(decided) = owner_decision(&owner, tried, &written, r, cx) {
        return decided;
    }
    written.text = rust_type_text_at(&args).to_string();
    RustCallResult::Answer(
        rust_typed_method_call(
            &rust_read_type(&written, r, cx),
            &r.reference_name,
            r,
            cx,
            0,
        )
        .flatten(),
    )
}

/// What the lending owner decides itself; `None` when the call goes on to the type it lends (an `Option` or `Result`
/// after `?`, a pointer before it). A `?` on a pointer or `Pin` is not this shape; another std type or a generic
/// answers no project method.
fn owner_decision(
    owner: &str,
    tried: bool,
    written: &RustWrittenType,
    r: &UnresolvedRef,
    cx: RustCx,
) -> Option<RustCallResult> {
    match owner {
        "Pin" => Some(if tried {
            RustCallResult::NotApplicable
        } else {
            pinned_call(written, r, cx)
        }),
        "Option" | "Result" => (!tried).then_some(RustCallResult::Answer(None)),
        "Box" | "NonNull" | "Rc" | "Arc" | "Cow" => tried.then_some(RustCallResult::NotApplicable),
        _ if rust_is_std_type(owner) || rust_generic_bounds(owner, written, cx).is_some() => {
            Some(RustCallResult::Answer(None))
        }
        _ => Some(RustCallResult::NotApplicable),
    }
}

fn pinned_call(written: &RustWrittenType, r: &UnresolvedRef, cx: RustCx) -> RustCallResult {
    let read = rust_read_type(written, r, cx);
    let inner = match &read.kind {
        resolve_rust_types::RustTypeKind::Named { name, .. } => Some(name.as_str()),
        _ => None,
    };
    let own = inner.map_or_else(Vec::new, |inner| {
        rust_methods_named(inner, &r.reference_name, cx)
    });
    let methods = rust_through_wrapper("Pin", &r.reference_name, own, inner, cx);
    let inherent: Vec<_> = methods
        .iter()
        .filter(|m| !is_rust_trait_impl_method(m, cx))
        .cloned()
        .collect();
    RustCallResult::Answer(rust_pick_method(
        if inherent.is_empty() {
            &methods
        } else {
            &inherent
        },
        &[],
        r,
        0.9,
        cx,
    ))
}
