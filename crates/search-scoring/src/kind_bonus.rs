//! `kind_bonus`: the fork's `kindBonus` (query-utils.ts:483-510).

use ::shared_model::NodeKind;

/// The ranking bonus for a node's kind: callables and type-like declarations above values and imports.
pub fn kind_bonus(kind: NodeKind) -> i32 {
    match kind {
        NodeKind::Function | NodeKind::Method => 10,
        NodeKind::Interface | NodeKind::Trait | NodeKind::Route | NodeKind::Protocol => 9,
        NodeKind::Class | NodeKind::Component => 8,
        NodeKind::TypeAlias | NodeKind::Struct | NodeKind::Union => 6,
        NodeKind::Enum => 5,
        NodeKind::Module | NodeKind::Namespace => 4,
        NodeKind::Property | NodeKind::Field | NodeKind::Constant | NodeKind::EnumMember => 3,
        NodeKind::Variable => 2,
        NodeKind::Import | NodeKind::Export => 1,
        NodeKind::Parameter | NodeKind::File => 0,
    }
}
