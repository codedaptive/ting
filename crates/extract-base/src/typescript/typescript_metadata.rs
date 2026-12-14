//! TypeScript's symbol metadata, fork 4fdda779 languages/typescript.ts:244-296.

use super::has_async_child;
use super::has_export_ancestor::has_export_ancestor;
use super::has_static_modifier;
use super::is_ambient_export::is_ambient_export;
use super::is_const_declaration;
use super::TypeScriptExtractor;
use ::shared_model::Visibility;
use ::tree_sitter::Node;
use crate::context::MetadataHooks;
use crate::positions::WalkSource;
use crate::syntax::is_js_whitespace;

impl MetadataHooks for TypeScriptExtractor {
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

/// The parameters as written, then `: ` and the return type without its own leading `:` and whitespace.
pub fn signature(node: Node, source: &WalkSource<'_>) -> Option<String> {
    let mut signature = source.node_text(node.child_by_field_name("parameters")?).to_string();
    if let Some(result) = node.child_by_field_name("return_type") {
        let written = source.node_text(result);
        signature.push_str(": ");
        signature.push_str(
            written
                .strip_prefix(':')
                .map_or(written, |rest| rest.trim_start_matches(is_js_whitespace)),
        );
    }
    Some(signature)
}

/// Read a written access modifier, leaving unmarked members unspecified.
pub fn visibility(node: Node, source: &WalkSource<'_>) -> Option<Visibility> {
    node.children(&mut node.walk())
        .filter(|child| child.kind() == "accessibility_modifier")
        .find_map(|child| match source.node_text(child) {
            "public" => Some(Visibility::Public),
            "private" => Some(Visibility::Private),
            "protected" => Some(Visibility::Protected),
            _ => None,
        })
}

/// A declaration is exported by an export statement or an ambient module.
pub fn explicit_or_ambient_export(node: Node) -> bool {
    has_export_ancestor(node) || is_ambient_export(node)
}
