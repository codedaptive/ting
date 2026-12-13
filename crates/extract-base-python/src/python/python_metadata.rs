//! Python's symbol metadata, fork 4fdda779 languages/python.ts:53-75.

use super::python_signature::python_signature;
use super::PythonExtractor;
use ::tree_sitter::Node;
use extract_base_context::MetadataHooks;
use extract_base_positions::WalkSource;

impl MetadataHooks for PythonExtractor {
    fn signature(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        python_signature(node, source)
    }
    /// python.ts:63-66: true when the sibling just before the definition is an `async` token, otherwise false.
    fn is_async(&self, node: Node) -> Option<bool> {
        Some(node.prev_sibling().is_some_and(|prev| prev.kind() == "async"))
    }
    /// python.ts:67-75: true when the named sibling just before the definition is a decorator whose text contains
    /// `staticmethod`, otherwise false.
    fn is_static_in(&self, node: Node, source: &WalkSource<'_>) -> Option<bool> {
        Some(
            node.prev_named_sibling()
                .is_some_and(|prev| prev.kind() == "decorator" && source.node_text(prev).contains("staticmethod")),
        )
    }
}
