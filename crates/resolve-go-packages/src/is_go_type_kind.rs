//! `is_go_type_kind`: the node kinds a Go `type` declaration produces.

use shared_model::NodeKind;

/// Whether `kind` is one a Go `type` declaration produces: struct, interface or type alias (fork
/// `src/resolution/name-matcher.ts:25881`, `GO_TYPE_KINDS`).
pub fn is_go_type_kind(kind: NodeKind) -> bool {
    matches!(kind, NodeKind::Struct | NodeKind::Interface | NodeKind::TypeAlias)
}
