//! `is_type_kind`: can a node of this kind be a type?

use shared_model::NodeKind;

/// Whether `kind` is one the Swift rules treat as a type: `class`, `struct`, `enum`, `interface`, `protocol`,
/// `type_alias`. (An `extension` is indexed as a `class`.)
pub fn is_type_kind(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Class
            | NodeKind::Struct
            | NodeKind::Enum
            | NodeKind::Interface
            | NodeKind::Protocol
            | NodeKind::TypeAlias
    )
}
