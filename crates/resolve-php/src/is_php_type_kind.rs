//! `is_php_type_kind`: whether a node kind declares a PHP type.

use shared_model::NodeKind;

/// Whether `kind` is one of the kinds a PHP type is declared as: class, trait, interface or enum (fork
/// `PHP_TYPE_KINDS`, `name-matcher.ts:9174`).
pub(crate) fn is_php_type_kind(kind: NodeKind) -> bool {
    matches!(kind, NodeKind::Class | NodeKind::Trait | NodeKind::Interface | NodeKind::Enum)
}
