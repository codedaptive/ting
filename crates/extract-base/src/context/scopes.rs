use extract_base_context::Walker as _;
use crate::context::NativeWalker;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;

impl NativeWalker<'_> {
    /// Only the current semantic owner classifies functions as members; a file or a namespace does not.
    pub(crate) fn inside_class(&self) -> bool {
        self.node_stack
            .last()
            .and_then(|id| self.result.nodes.iter().find(|n| n.id == *id))
            .is_some_and(|n| {
                matches!(
                    n.kind,
                    NodeKind::Class
                        | NodeKind::Struct
                        | NodeKind::Union
                        | NodeKind::Interface
                        | NodeKind::Trait
                        | NodeKind::Enum
                        | NodeKind::Module
                        | NodeKind::EnumMember
                )
            })
    }

    /// The main visitor over a node's named children in source order.
    pub(crate) fn visit_named_children(&mut self, node: Node) {
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            self.visit_node(child);
        }
    }
}
