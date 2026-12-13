//! `rust_wrapper_method`: a std wrapper's project impl precedes deref, except a held wrapped-self method.

use resolve_rust_calls::{rust_methods_named, rust_pick_method};
use crate::rust_typed_method_call::rust_typed_method_call;
use resolve_rust_call_shape::rust_self_wrapper;
use resolve_rust_impls::rust_trait_impl_header;
use resolve_rust_type_lookup::rust_type_lookup;
use resolve_rust_types::RustTypeKind;
use resolve_rust_types::RustTypeRead;
use resolve_rust_context::RustCx;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;

pub(crate) fn rust_wrapper_method(
    read: &RustTypeRead,
    method: &str,
    r: &UnresolvedRef,
    cx: RustCx,
    depth: usize,
) -> Option<ResolvedRef> {
    let outer = read
        .wrappers
        .first()
        .filter(|w| matches!(w.as_str(), "Pin" | "Box" | "Rc" | "Arc"))?;
    if !rust_type_lookup(outer, &[], &read.written.file, read.written.at, r, cx)
        .0
        .is_empty()
    {
        return None;
    }
    let held = match &read.kind {
        RustTypeKind::Named { name, .. } => Some(name.as_str()),
        _ => None,
    };
    let methods: Vec<_> = rust_methods_named(outer, method, cx)
        .into_iter()
        .filter(|m| {
            rust_self_wrapper(m).is_none()
                && rust_trait_impl_header(m, cx).is_some_and(|h| {
                    h.self_args
                        .iter()
                        .any(|a| h.params.contains(a) || Some(a.as_str()) == held)
                })
        })
        .collect();
    if methods.is_empty() {
        return None;
    }
    let mut inner = read.clone();
    inner.wrappers.remove(0);
    if let Some(found) = rust_typed_method_call(&inner, method, r, cx, depth).flatten() {
        if cx
            .ctx
            .get_node_by_id(&found.target_node_id)
            .is_some_and(|n| rust_self_wrapper(&n).as_ref() == Some(outer))
        {
            return Some(found);
        }
    }
    rust_pick_method(&methods, &[], r, 0.9, cx)
}
