//! `rust_traits_method_call`: typed trait objects and bounds name trait declarations, not arbitrary impls.

use resolve_rust_calls::{rust_provided_method, rust_trait_methods, rust_trait_of};
use resolve_rust_types::rust_path_head;
use resolve_rust_type_lookup::rust_type_lookup;
use resolve_rust_types::RustWrittenType;
use resolve_rust_context::RustCx;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::NodeKind;

/// Outer `None` means no project trait declaration was located; `Some(None)` is an authoritative no-target.
pub fn rust_traits_method_call(
    traits: &[String],
    written: &RustWrittenType,
    method: &str,
    r: &UnresolvedRef,
    cx: RustCx,
) -> Option<Option<ResolvedRef>> {
    let mut found = Vec::new();
    let mut project = false;
    for b in traits {
        let Some((path, name, _)) = rust_path_head(b) else {
            continue;
        };
        let nodes: Vec<_> = rust_type_lookup(&name, &path, &written.file, written.at, r, cx)
            .0
            .into_iter()
            .filter(|n| n.kind == NodeKind::Trait)
            .collect();
        project |= !nodes.is_empty();
        found.extend(rust_trait_methods(&nodes, method, r, cx, 0));
    }
    if !project {
        return None;
    }
    if let Some(first) = found.first() {
        let owner = rust_trait_of(first, cx).map(|n| n.id);
        return Some(
            found
                .iter()
                .all(|m| rust_trait_of(m, cx).map(|n| n.id) == owner)
                .then(|| ResolvedRef::new(r, &first.id, 0.9, ResolvedBy::InstanceMethod)),
        );
    }
    Some(rust_provided_method(None, &[], traits, method, r, cx).flatten())
}
