//! Kotlin's signature, visibility, flags, multiplatform markers and return type (kotlin.ts:497-562 at 4fdda779).

use super::extract_kotlin_return_type::extract_kotlin_return_type;
use super::kotlin_signature::kotlin_signature;
use super::kotlin_visibility::kotlin_visibility;
use super::KotlinExtractor;
use ::extract_base::tree_sitter::MetadataHooks;
use ::shared_model::Visibility;
use ::tree_sitter::Node;
use ::extract_base::tree_sitter::WalkSource;

impl MetadataHooks for KotlinExtractor {
    fn signature(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        kotlin_signature(node, source)
    }
    fn visibility_in(&self, node: Node, source: &WalkSource<'_>) -> Option<Visibility> {
        Some(kotlin_visibility(node, source))
    }
    /// Kotlin has no `static`; companion objects take its place.
    fn is_static(&self, _node: Node) -> Option<bool> {
        Some(false)
    }
    /// A `suspend` modifier marks a coroutine.
    fn is_async_in(&self, node: Node, source: &WalkSource<'_>) -> Option<bool> {
        Some(
            node.children(&mut node.walk())
                .any(|child| child.kind() == "modifiers" && source.node_text(child).contains("suspend")),
        )
    }
    /// `expect` / `actual` from `modifiers > platform_modifier`, matched as AST nodes so an annotation argument
    /// or identifier named `actual` cannot match; they let the resolver pair a common declaration with its
    /// platform implementations.
    fn modifiers(&self, node: Node) -> Vec<String> {
        let mut out = Vec::new();
        for modifiers in node.children(&mut node.walk()).filter(|c| c.kind() == "modifiers") {
            for platform in modifiers.children(&mut modifiers.walk()).filter(|c| c.kind() == "platform_modifier") {
                out.extend(
                    platform
                        .children(&mut platform.walk())
                        .filter(|kw| matches!(kw.kind(), "expect" | "actual"))
                        .map(|kw| kw.kind().to_string()),
                );
            }
        }
        out
    }
    fn return_type(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        extract_kotlin_return_type(node, source)
    }
}
