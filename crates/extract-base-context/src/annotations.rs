use crate::ExtractorContext;
use ::tree_sitter::Node;
use extract_base_syntax::type_annotations_enabled;

impl ExtractorContext<'_> {
    /// Callable annotation references default to the active scope.
    pub fn extract_type_annotations(&mut self, node: Node) {
        if let Some(owner) = self.node_stack.last().cloned() {
            self.extract_type_annotations_for(node, &owner);
        }
    }

    /// Type references emitted from the active semantic scope.
    pub fn extract_type_refs_from_subtree(&mut self, node: Node) {
        if let Some(owner) = self.node_stack.last().cloned() {
            self.extract_type_refs_from_subtree_for(node, &owner);
        }
    }

    /// The annotation's types are dependencies of `owner_id`: the enclosing executable owner for a local, which gets
    /// no node of its own. Ordinary body recursion still visits the initializer.
    pub fn extract_variable_type_annotation_for(&mut self, node: Node, owner_id: &str) {
        if !type_annotations_enabled(self.extractor.language()) {
            return;
        }
        let mut cursor = node.walk();
        let annotation = node.named_children(&mut cursor).find(|n| n.kind() == "type_annotation");
        if let Some(annotation) = annotation {
            self.extract_type_refs_from_subtree_for(annotation, owner_id);
        }
    }

    /// The same pass from the active scope's owner.
    pub fn extract_variable_type_annotation(&mut self, node: Node) {
        let Some(owner) = self.node_stack.last().filter(|id| !id.is_empty()).cloned() else {
            return;
        };
        self.extract_variable_type_annotation_for(node, &owner);
    }
}
