//! `is_component_kind`: the fork's COMPONENT_KINDS (4fdda779 frameworks/react.ts:2391).

use ::shared_model::NodeKind;

/// What renders on its own: a component, function or class.
pub fn is_component_kind(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Component | NodeKind::Function | NodeKind::Class
    )
}
