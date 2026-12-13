//! `is_rust_module_item_kind`: is a node kind one a Rust module declares with a visibility of its own?

use shared_model::NodeKind;

/// The kinds of Rust items declared in a module, whose own `pub` (or its absence) says who can name them (the fork's
/// `RUST_MODULE_ITEM_KINDS`).
pub fn is_rust_module_item_kind(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Function
            | NodeKind::Struct
            | NodeKind::Enum
            | NodeKind::Union
            | NodeKind::TypeAlias
            | NodeKind::Trait
            | NodeKind::Constant
            | NodeKind::Variable
    )
}
