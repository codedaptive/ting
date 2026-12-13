//! `rust_named_type_call`: named types resolve through aliases, inherent methods, traits and custom Deref.

use resolve_rust_calls::{rust_methods_named, rust_outside_type_call, rust_owned_methods, rust_pick_method, rust_specialized, rust_trait_impl_call, rust_trait_of};
use crate::rust_traits_method_call::rust_traits_method_call;
use crate::rust_typed_method_call::rust_typed_method_call;
use resolve_rust_context::is_rust_trait_impl_method;
use resolve_rust_types::rust_alias_target;
use resolve_rust_types::rust_read_type;
use resolve_rust_type_lookup::rust_type_lookup;
use resolve_rust_types::RustTypeKind;
use resolve_rust_types::RustTypeRead;
use resolve_rust_context::RustCx;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;
use shared_model::NodeKind;

/// Outer `None` leaves the call unread; `Some(None)` is an authoritative no-target. The first stage that applies
/// answers; within a project type, the fallback stages run only after its methods of the name decide nothing.
pub(crate) fn rust_named_type_call(
    read: &RustTypeRead,
    method: &str,
    r: &UnresolvedRef,
    cx: RustCx,
    depth: usize,
) -> Option<Option<ResolvedRef>> {
    let RustTypeKind::Named { name, path, args } = &read.kind else {
        return None;
    };
    let (nodes, outside, undeclared, real) =
        rust_type_lookup(name, path, &read.written.file, read.written.at, r, cx);
    if outside || (undeclared && rust_methods_named(&real, method, cx).is_empty()) {
        return Some(rust_outside_type_call(
            &real,
            args,
            read.by_ref,
            method,
            r,
            cx,
        ));
    }
    if !nodes.is_empty() && nodes.iter().all(|n| n.kind == NodeKind::Trait) {
        return rust_traits_method_call(&[name.clone()], &read.written, method, r, cx);
    }
    if nodes.len() == 1 && nodes[0].kind == NodeKind::TypeAlias {
        return alias_call(&nodes[0], method, r, cx, depth);
    }
    owned_call(&real, args, &nodes, method, r, cx, depth)
}

/// A type alias: methods its own impls declare, else the aliased type's.
fn alias_call(
    alias: &Node,
    method: &str,
    r: &UnresolvedRef,
    cx: RustCx,
    depth: usize,
) -> Option<Option<ResolvedRef>> {
    let own: Vec<_> = rust_methods_named(&alias.name, method, cx)
        .into_iter()
        .filter(|m| !is_rust_trait_impl_method(m, cx) && rust_trait_of(m, cx).is_none())
        .collect();
    if !own.is_empty() {
        return Some(rust_pick_method(
            &own,
            &[alias.file_path.clone()],
            r,
            0.9,
            cx,
        ));
    }
    // Bound alias expansion to four lookup levels so cyclic aliases leave the decision unread.
    if depth >= 4 {
        return None;
    }
    rust_typed_method_call(
        &rust_read_type(&rust_alias_target(alias, cx)?, r, cx),
        method,
        r,
        cx,
        depth + 1,
    )
}

/// A project type, for the owners its lookup selected under the declared name `real`: its inherent methods, else its
/// trait impls' methods, whose answer is final even when it is no target (two callable traits: Rust asks which; fork
/// name-matcher.ts:13563-13591). The fallback stages run when it has no method of the name, or its inherent methods
/// pick none. Unread cross-file ownership stops here.
fn owned_call(
    real: &str,
    args: &str,
    nodes: &[Node],
    method: &str,
    r: &UnresolvedRef,
    cx: RustCx,
    depth: usize,
) -> Option<Option<ResolvedRef>> {
    let owners = crate::rust_method_owners::rust_method_owners(real, method, nodes, r, cx)?;
    let files: Vec<String> = owners.iter().map(|n| n.file_path.clone()).collect();
    let own = rust_owned_methods(real, method, &owners, r, cx);
    let inherent: Vec<_> = own
        .iter()
        .filter(|m| !is_rust_trait_impl_method(m, cx))
        .cloned()
        .collect();
    if !inherent.is_empty() {
        let result = rust_pick_method(&rust_specialized(inherent, args, cx), &files, r, 0.9, cx);
        if result.is_some() {
            return Some(result);
        }
    } else if !own.is_empty() {
        return Some(rust_trait_impl_call(own, args, &files, r, cx));
    }
    crate::rust_type_method_fallback::rust_type_method_fallback(real, &files, method, r, cx, depth)
}
