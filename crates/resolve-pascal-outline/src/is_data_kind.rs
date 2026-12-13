//! `is_data_kind`: whether a node kind holds a value rather than runs code.

use ::shared::NodeKind;

/// A field, property, variable, constant or enum value (the fork's `DATA_KINDS`, pascal-scope.ts:66).
pub fn is_data_kind(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Field | NodeKind::Property | NodeKind::Variable | NodeKind::Constant | NodeKind::EnumMember
    )
}
