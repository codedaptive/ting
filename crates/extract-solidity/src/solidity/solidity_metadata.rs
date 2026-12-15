//! Solidity's signature, visibility and constness (fork solidity.ts:94-142).

use super::{solidity_signature, SolidityExtractor};
use ::extract_base::tree_sitter::MetadataHooks;
use ::shared_model::Visibility;
use ::tree_sitter::Node;
use ::extract_base::tree_sitter::WalkSource;

impl MetadataHooks for SolidityExtractor {
    fn signature(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        Some(solidity_signature(node, source))
    }
    /// `external` is public here: callable from outside the contract.
    fn visibility_in(&self, node: Node, source: &WalkSource<'_>) -> Option<Visibility> {
        let mut cursor = node.walk();
        let visibility = node
            .named_children(&mut cursor)
            .filter(|child| child.kind() == "visibility")
            .find_map(|child| match source.node_text(child).trim() {
                "public" | "external" => Some(Visibility::Public),
                "private" => Some(Visibility::Private),
                "internal" => Some(Visibility::Internal),
                _ => None,
            });
        visibility
    }
    fn is_const(&self, node: Node) -> bool {
        node.kind() == "constant_variable_declaration"
    }
}
