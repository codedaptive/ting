//! `is_class_kind`: whether a node kind declares a class for the Pascal scope rules.

use shared_model::NodeKind;

/// A class, a record (`struct`) or an interface (the fork's `CLASS_KINDS`, pascal-scope.ts:58).
pub fn is_class_kind(kind: NodeKind) -> bool {
    matches!(kind, NodeKind::Class | NodeKind::Struct | NodeKind::Interface)
}
