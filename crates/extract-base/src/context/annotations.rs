use crate::context::NativeWalker;
use ::tree_sitter::Node;
use crate::syntax::type_annotations_enabled;

impl NativeWalker<'_> {
    /// Callable annotation references default to the active scope.
    pub(crate) fn extract_type_annotations(&mut self, node: Node) {
        if let Some(owner) = self.node_stack.last().cloned() {
            crate::types::extract_type_annotations_for(self, node, &owner);
        }
    }

    /// The annotation's types are dependencies of `owner_id`: the enclosing executable owner for a local, which gets
    /// no node of its own. Ordinary body recursion still visits the initializer.
    pub(crate) fn extract_variable_type_annotation_for(&mut self, node: Node, owner_id: &str) {
        if !type_annotations_enabled(self.extractor.language()) {
            return;
        }
        let mut cursor = node.walk();
        let annotation = node.named_children(&mut cursor).find(|n| n.kind() == "type_annotation");
        if let Some(annotation) = annotation {
            crate::types::extract_type_refs_from_subtree_for(self, annotation, owner_id);
        }
    }

    /// The same pass from the active scope's owner.
    pub(crate) fn extract_variable_type_annotation(&mut self, node: Node) {
        let Some(owner) = self.node_stack.last().filter(|id| !id.is_empty()).cloned() else {
            return;
        };
        self.extract_variable_type_annotation_for(node, &owner);
    }
}
