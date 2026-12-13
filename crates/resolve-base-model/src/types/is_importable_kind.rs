//! `is_importable_kind`: can an `imports` reference resolve to this node kind?

use ::shared_model::NodeKind;

/// False for members that only exist inside a type (property, field, method, enum member, parameter): no language
/// imports one of those, only the type that holds it.
pub fn is_importable_kind(kind: NodeKind) -> bool {
    !matches!(
        kind,
        NodeKind::Property
            | NodeKind::Field
            | NodeKind::Method
            | NodeKind::EnumMember
            | NodeKind::Parameter
    )
}
