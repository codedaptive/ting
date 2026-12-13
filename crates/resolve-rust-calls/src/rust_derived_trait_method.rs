//! `rust_derived_trait_method`: a provided method of a project trait the receiver's type derives.

use crate::rust_derived_type_names::rust_derived_type_names;
use crate::rust_has_body::rust_has_body;
use crate::rust_trait_in_scope::rust_trait_in_scope;
use crate::rust_trait_methods::rust_trait_methods;
use crate::rust_trait_of::rust_trait_of;
use resolve_rust_type_lookup::rust_type_lookup;
use resolve_rust_types::RustTypeKind;
use resolve_rust_types::RustTypeRead;
use resolve_rust_context::RustCx;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::NodeKind;

/// The fork's `rustDerivedTraitMethod` (26761–26794), which only a written receiver tries, after its typed lookup
/// named no method (26745): `#[derive(TypedPath)] struct UsersShow` reaches `TypedPath::with_query_params` through the
/// impl the derive writes, which the index does not hold. The type is looked up where it is written, so a `use … as`
/// selects the declaration it names, and only that one declaration's derives count; an outside type or several
/// owners give none. `None` unless exactly one derived trait in scope at the call declares the method with a body.
pub fn rust_derived_trait_method(
    read: &RustTypeRead,
    method: &str,
    r: &UnresolvedRef,
    cx: RustCx,
) -> Option<ResolvedRef> {
    let RustTypeKind::Named { name, path, .. } = &read.kind else {
        return None;
    };
    let (nodes, outside, _, _) =
        rust_type_lookup(name, path, &read.written.file, read.written.at, r, cx);
    if outside {
        return None;
    }
    let mut found = Vec::new();
    for derived in rust_derived_type_names(&nodes, cx) {
        let traits: Vec<_> = cx
            .ctx
            .get_nodes_by_name(&derived)
            .into_iter()
            .filter(|n| n.kind == NodeKind::Trait && n.language == Language::Rust)
            .collect();
        for m in rust_trait_methods(&traits, method, r, cx, 0) {
            let Some(t) = rust_trait_of(&m, cx) else {
                continue;
            };
            if rust_has_body(&m, cx) && rust_trait_in_scope(&t.name, r, &m, cx) {
                found.push((t.id, m));
            }
        }
    }
    let (owner, first) = found.first()?;
    found
        .iter()
        .all(|(o, _)| o == owner)
        .then(|| ResolvedRef::new(r, &first.id, 0.85, ResolvedBy::InstanceMethod))
}
