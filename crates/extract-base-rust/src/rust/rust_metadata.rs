//! Rust defaults to private; the async flag checks direct children, not modifier descendants.

use super::{extract_rust_return_type::extract_rust_return_type, RustExtractor};
use ::shared::Visibility;
use ::tree_sitter::Node;
use extract_base_context::MetadataHooks;
use extract_base_positions::WalkSource;

impl MetadataHooks for RustExtractor {
    fn signature(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        let mut signature = source.node_text(node.child_by_field_name("parameters")?).to_string();
        if let Some(result) = node.child_by_field_name("return_type") {
            signature.push_str(" -> ");
            signature.push_str(source.node_text(result));
        }
        Some(signature)
    }
    fn visibility_in(&self, node: Node, source: &WalkSource<'_>) -> Option<Visibility> {
        Some(
            match node
                .children(&mut node.walk())
                .find(|child| child.kind() == "visibility_modifier")
            {
                Some(modifier) if source.node_text(modifier).contains("pub") => Visibility::Public,
                _ => Visibility::Private,
            },
        )
    }
    fn is_async_in(&self, node: Node, _source: &WalkSource<'_>) -> Option<bool> {
        Some(node.children(&mut node.walk()).any(|child| child.kind() == "async"))
    }
    fn return_type(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        extract_rust_return_type(node, source)
    }
}
