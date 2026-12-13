//! `rust_renamed_kinds`: what a bare Rust name a `use` renames may be, by the reference's kind.

use resolve_receiver_words::is_rust_module_item_kind;
use shared_model::EdgeKind;
use shared_model::NodeKind;
use shared_model::ReferenceKind;

fn call_kind(k: NodeKind) -> bool {
    matches!(k, NodeKind::Function | NodeKind::Struct | NodeKind::Union | NodeKind::EnumMember | NodeKind::Variable | NodeKind::Constant)
}

fn function_kind(k: NodeKind) -> bool {
    k == NodeKind::Function
}

fn reference_kind(k: NodeKind) -> bool {
    is_rust_module_item_kind(k) || k == NodeKind::EnumMember
}

/// The kinds a bare Rust name the scope binds may target for a reference of `kind` (the fork's `RUST_RENAMED_KINDS`):
/// a call a function, a struct or union, a variant, a variable or a constant; a function value a function; a
/// `references` reference a module item or a variant. `None` for the other kinds, which the scope does not answer.
pub(crate) fn rust_renamed_kinds(kind: ReferenceKind) -> Option<fn(NodeKind) -> bool> {
    match kind {
        ReferenceKind::Edge(EdgeKind::Calls) => Some(call_kind),
        ReferenceKind::FunctionRef => Some(function_kind),
        ReferenceKind::Edge(EdgeKind::References) => Some(reference_kind),
        _ => None,
    }
}
