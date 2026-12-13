//! JavaScript's symbol metadata, fork 4fdda779 languages/javascript.ts:62-92: no return type in the signature,
//! no visibility, and no ambient exports.

use super::JavaScriptExtractor;
use crate::typescript::{has_async_child, has_export_ancestor, has_static_modifier, is_const_declaration};
use ::tree_sitter::Node;
use extract_base_context::MetadataHooks;
use extract_base_positions::WalkSource;

impl MetadataHooks for JavaScriptExtractor {
    fn signature(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        node.child_by_field_name("parameters")
            .map(|params| source.node_text(params).to_string())
    }
    fn is_exported(&self, node: Node, _source: &WalkSource<'_>) -> Option<bool> {
        Some(has_export_ancestor(node))
    }
    fn is_async(&self, node: Node) -> Option<bool> {
        Some(has_async_child(node))
    }
    fn is_static(&self, node: Node) -> Option<bool> {
        Some(has_static_modifier(node))
    }
    fn is_const(&self, node: Node) -> bool {
        is_const_declaration(node)
    }
}
