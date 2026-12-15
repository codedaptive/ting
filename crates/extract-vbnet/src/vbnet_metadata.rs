//! VB.NET's visibility, Shared, Const, Async and return type, from case-insensitive member modifiers
//! (languages/vbnet.ts:25-44, 89-101).

use super::{has_modifier, vbnet_return_type, VbnetExtractor};
use ::extract_base::tree_sitter::MetadataHooks;
use ::shared_model::Visibility;
use ::tree_sitter::Node;
use ::extract_base::tree_sitter::WalkSource;

impl MetadataHooks for VbnetExtractor {
    /// `Protected Friend` and `Private Protected` are two modifiers each, so they read as protected and private,
    /// like C#'s `protected internal` and `private protected`. VB members default to Public in practice.
    fn visibility_in(&self, node: Node, source: &WalkSource<'_>) -> Option<Visibility> {
        let visibility = if has_modifier(node, source, "private") {
            Visibility::Private
        } else if has_modifier(node, source, "protected") {
            Visibility::Protected
        } else if has_modifier(node, source, "friend") {
            Visibility::Internal
        } else {
            Visibility::Public
        };
        Some(visibility)
    }
    fn is_static_in(&self, node: Node, source: &WalkSource<'_>) -> Option<bool> {
        Some(has_modifier(node, source, "shared"))
    }
    fn is_const_in(&self, node: Node, source: &WalkSource<'_>) -> bool {
        has_modifier(node, source, "const") || (has_modifier(node, source, "shared") && has_modifier(node, source, "readonly"))
    }
    fn is_async_in(&self, node: Node, source: &WalkSource<'_>) -> Option<bool> {
        Some(has_modifier(node, source, "async"))
    }
    fn return_type(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        vbnet_return_type(node, source)
    }
}
