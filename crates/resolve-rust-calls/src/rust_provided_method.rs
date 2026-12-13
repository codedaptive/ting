//! `rust_provided_method`: a unique trait's provided method, for a type with an impl of the trait.

use crate::rust_has_body::rust_has_body;
use crate::rust_trait_implemented::rust_trait_implemented;
use crate::rust_trait_in_scope::rust_trait_in_scope;
use crate::rust_trait_of::rust_trait_of;
use resolve_rust_context::RustCx;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::NodeKind;

/// The fork's `rustProvidedMethod` (11700–11712): impl headers are read from source in `files` and the trait's
/// own file; derive-only evidence belongs to the written-receiver stage (`rust_derived_trait_method`). `None` means
/// no provided method; `Some(None)` means ambiguous provided methods.
pub fn rust_provided_method(
    name: Option<&str>,
    files: &[String],
    traits: &[String],
    method: &str,
    r: &UnresolvedRef,
    cx: RustCx,
) -> Option<Option<ResolvedRef>> {
    let mut found = Vec::new();
    for m in cx
        .ctx
        .get_nodes_by_name(method)
        .into_iter()
        .filter(|m| m.language == Language::Rust && m.kind == NodeKind::Method)
    {
        let Some(t) = rust_trait_of(&m, cx) else {
            continue;
        };
        if rust_has_body(&m, cx)
            && rust_trait_implemented(&t.name, Some(&t.file_path), name, files, traits, cx, 0)
            && rust_trait_in_scope(&t.name, r, &m, cx)
        {
            found.push((t.id, m));
        }
    }
    let first = found.first()?;
    Some(
        found
            .iter()
            .all(|(owner, _)| owner == &first.0)
            .then(|| ResolvedRef::new(r, &first.1.id, 0.85, ResolvedBy::InstanceMethod)),
    )
}
