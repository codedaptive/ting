//! `rust_typed_method_call`: Rust wrapper lookup precedes the held type's dedicated lookup.

use resolve_rust_calls::{rust_methods_named, rust_outside_type_call, rust_pick_method, rust_trait_of};
use crate::rust_named_type_call::rust_named_type_call;
use crate::rust_traits_method_call::rust_traits_method_call;
use crate::rust_wrapper_method::rust_wrapper_method;
use resolve_rust_context::is_rust_trait_impl_method;
use resolve_rust_type_lookup::rust_std_methods;
use resolve_rust_type_lookup::rust_type_lookup;
use resolve_rust_types::RustTypeKind;
use resolve_rust_types::RustTypeRead;
use resolve_rust_context::RustCx;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;

/// Outer `None` leaves the decision open: unread type, ambiguous owners, unlocated trait or incomplete alias lookup;
/// `Some(None)` authoritatively names no project method.
pub fn rust_typed_method_call(
    read: &RustTypeRead,
    method: &str,
    r: &UnresolvedRef,
    cx: RustCx,
    depth: usize,
) -> Option<Option<ResolvedRef>> {
    if matches!(read.kind, RustTypeKind::Unread) {
        return None;
    }
    if read
        .wrappers
        .iter()
        .any(|w| rust_std_methods(w, method, true))
    {
        return Some(None);
    }
    if let Some(picked) = project_wrapper_call(read, method, r, cx) {
        return Some(picked);
    }
    if let Some(found) = rust_wrapper_method(read, method, r, cx, depth) {
        return Some(Some(found));
    }
    match &read.kind {
        RustTypeKind::Outside(name) => {
            Some(rust_outside_type_call(name, "", read.by_ref, method, r, cx))
        }
        RustTypeKind::Traits(traits) => {
            rust_traits_method_call(traits, &read.written, method, r, cx)
        }
        RustTypeKind::Named { .. } => rust_named_type_call(read, method, r, cx, depth),
        RustTypeKind::Unread => None,
    }
}

/// The first wrapper the project declares with an inherent `method` of its own decides the call: `Some` holds that
/// pick, which may be no target. `None` when no project wrapper has one, so the held type's lookup goes on.
fn project_wrapper_call(
    read: &RustTypeRead,
    method: &str,
    r: &UnresolvedRef,
    cx: RustCx,
) -> Option<Option<ResolvedRef>> {
    for wrapper in &read.wrappers {
        let own: Vec<_> = rust_methods_named(wrapper, method, cx)
            .into_iter()
            .filter(|m| !is_rust_trait_impl_method(m, cx) && rust_trait_of(m, cx).is_none())
            .collect();
        if own.is_empty() {
            continue;
        }
        let lookup = rust_type_lookup(wrapper, &[], &read.written.file, read.written.at, r, cx);
        if !lookup.1 && !lookup.0.is_empty() {
            return Some(rust_pick_method(
                &own,
                &lookup
                    .0
                    .iter()
                    .map(|n| n.file_path.clone())
                    .collect::<Vec<_>>(),
                r,
                0.9,
                cx,
            ));
        }
    }
    None
}
