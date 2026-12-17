//! `is_exported_component_kind`: the fork's EXPORTED_COMPONENT_KINDS (4fdda779 frameworks/react.ts:518-519).

use ::shared_model::NodeKind;

use crate::is_component_kind::is_component_kind;

/// What a module can export as a component: a declaration, or a value holding one.
pub fn is_exported_component_kind(kind: NodeKind) -> bool {
    is_component_kind(kind) || matches!(kind, NodeKind::Constant | NodeKind::Variable)
}
