//! `is_jsx_child_kind`: the fork's `JSX_CHILD_KINDS` (4fdda779 callback-synthesizer.ts:2033-2034).

use ::shared_model::NodeKind;

/// A tag names a component, function or class; one that names only a type is markup.
pub fn is_jsx_child_kind(kind: NodeKind) -> bool {
    matches!(kind, NodeKind::Component | NodeKind::Function | NodeKind::Class)
}
