//! Read TypeScript metadata and add the decorator names on ArkTS members.

use extract_base::typescript::{explicit_or_ambient_export, has_async_child, has_static_modifier, is_const_declaration, signature, visibility};
use super::collect_decorator_names::collect_decorator_names;
use super::ArktsExtractor;
use extract_base_context::MetadataHooks;
use extract_base_positions::WalkSource;
use ::shared_model::Visibility;
use ::tree_sitter::Node;

/// The declarations whose decorators are surfaced (arkts.ts:31-37).
const DECORATED_MEMBER_TYPES: [&str; 4] =
    ["struct_declaration", "public_field_definition", "method_definition", "function_declaration"];

impl MetadataHooks for ArktsExtractor {
    fn modifiers_in(&self, node: Node, source: &WalkSource<'_>) -> Vec<String> {
        if !DECORATED_MEMBER_TYPES.contains(&node.kind()) {
            return Vec::new();
        }
        collect_decorator_names(node, source)
    }
    fn signature(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        signature(node, source)
    }
    fn visibility_in(&self, node: Node, source: &WalkSource<'_>) -> Option<Visibility> {
        visibility(node, source)
    }
    fn is_exported(&self, node: Node, _source: &WalkSource<'_>) -> Option<bool> {
        Some(explicit_or_ambient_export(node))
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
