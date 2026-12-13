//! Swift's modifier flags are present even when false; its default visibility is internal.

use super::extract_swift_return_type::extract_swift_return_type;
use super::SwiftExtractor;
use ::shared::Visibility;
use ::tree_sitter::Node;
use extract_base_context::MetadataHooks;
use extract_base_positions::WalkSource;

impl MetadataHooks for SwiftExtractor {
    fn signature(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        let params = node.child_by_field_name("parameter")?;
        let mut signature = source.node_text(params).to_string();
        if let Some(result) = node.child_by_field_name("return_type") {
            signature.push_str(" -> ");
            signature.push_str(source.node_text(result));
        }
        Some(signature)
    }
    fn visibility_in(&self, node: Node, source: &WalkSource<'_>) -> Option<Visibility> {
        for child in node.children(&mut node.walk()).filter(|c| c.kind() == "modifiers") {
            let text = source.node_text(child);
            if text.contains("public") {
                return Some(Visibility::Public);
            }
            if text.contains("private") {
                return Some(Visibility::Private);
            }
            if text.contains("internal") {
                return Some(Visibility::Internal);
            }
            if text.contains("fileprivate") {
                return Some(Visibility::Private);
            }
        }
        Some(Visibility::Internal)
    }
    fn is_static_in(&self, node: Node, source: &WalkSource<'_>) -> Option<bool> {
        Some(node.children(&mut node.walk()).any(|child| {
            child.kind() == "modifiers"
                && (source.node_text(child).contains("static") || source.node_text(child).contains("class"))
        }))
    }
    fn is_async_in(&self, node: Node, source: &WalkSource<'_>) -> Option<bool> {
        Some(
            node.children(&mut node.walk())
                .any(|child| child.kind() == "modifiers" && source.node_text(child).contains("async")),
        )
    }
    fn return_type(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        extract_swift_return_type(node, source)
    }
}
