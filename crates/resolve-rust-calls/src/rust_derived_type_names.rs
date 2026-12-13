//! `rust_derived_type_names`: derive evidence belongs to the one owner selected by type lookup.

use resolve_rust_types::rust_derived_names;
use resolve_rust_context::RustCx;
use shared_model::Node;
use shared_model::NodeKind;

/// The derives of the one struct, enum or union among `owners`, the declarations the call's written type selected in
/// its own context (the fork's `rustDerivedTraitMethod`). No owner or several give no derive evidence: the name is not
/// looked up again, so an alias or a namesake elsewhere never picks a declaration.
pub(crate) fn rust_derived_type_names(owners: &[Node], cx: RustCx) -> Vec<String> {
    let types: Vec<_> = owners
        .iter()
        .filter(|n| matches!(n.kind, NodeKind::Struct | NodeKind::Enum | NodeKind::Union))
        .collect();
    match types.as_slice() {
        [owner] => rust_derived_names(owner, cx),
        _ => vec![],
    }
}
