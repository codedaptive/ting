//! Choose the definition kinds for ordinary and full-text matches.
use crate::FindRelevantContextOptions;
use shared_model::NodeKind;

impl FindRelevantContextOptions {
    pub(super) fn ordinary_node_kinds(&self) -> &[NodeKind] {
        self.node_kinds.as_deref().unwrap_or(&[
            NodeKind::Function,
            NodeKind::Method,
            NodeKind::Class,
            NodeKind::Interface,
            NodeKind::TypeAlias,
            NodeKind::Struct,
            NodeKind::Union,
            NodeKind::Trait,
            NodeKind::Component,
            NodeKind::Route,
            NodeKind::Variable,
            NodeKind::Constant,
            NodeKind::Enum,
            NodeKind::Module,
            NodeKind::Namespace,
        ])
    }
}

/// context/index.ts's text-search fallback, in its order: every kind but `parameter` and `import`.
const TEXT_FALLBACK_KINDS: [NodeKind; 21] = [
    NodeKind::File,
    NodeKind::Module,
    NodeKind::Class,
    NodeKind::Struct,
    NodeKind::Union,
    NodeKind::Interface,
    NodeKind::Trait,
    NodeKind::Protocol,
    NodeKind::Function,
    NodeKind::Method,
    NodeKind::Property,
    NodeKind::Field,
    NodeKind::Variable,
    NodeKind::Constant,
    NodeKind::Enum,
    NodeKind::EnumMember,
    NodeKind::TypeAlias,
    NodeKind::Namespace,
    NodeKind::Export,
    NodeKind::Route,
    NodeKind::Component,
];

impl FindRelevantContextOptions {
    /// Unset and nonempty lists match the ordinary channels; only an explicit empty list differs.
    pub(super) fn text_node_kinds(&self) -> &[NodeKind] {
        match self.node_kinds.as_deref() {
            Some([]) => &TEXT_FALLBACK_KINDS,
            _ => self.ordinary_node_kinds(),
        }
    }
}
