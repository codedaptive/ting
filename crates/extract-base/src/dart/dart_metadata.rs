//! Dart's symbol metadata, fork 4fdda779 languages/dart.ts:651, 667-723.

use super::dart_signature::dart_signature;
use super::members::dart_inner_signature;
use super::members::dart_return_type;
use crate::syntax::named_child_of_kind;
use super::DartExtractor;
use ::shared_model::Visibility;
use ::tree_sitter::Node;
use crate::context::MetadataHooks;
use crate::positions::WalkSource;

impl MetadataHooks for DartExtractor {
    fn signature(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        dart_signature(node, source)
    }
    /// Dart's convention: a name starting with `_` is private, every other name public. A method is named by
    /// its inner function, getter or setter signature; a wrapper with none of them is public.
    fn visibility_in(&self, node: Node, source: &WalkSource<'_>) -> Option<Visibility> {
        let name = if node.kind() == "method_signature" {
            Some(dart_inner_signature(node))
                .filter(|sig| *sig != node)
                .and_then(|sig| named_child_of_kind(sig, "identifier"))
        } else {
            node.child_by_field_name("name")
        };
        let private = name.is_some_and(|n| source.node_text(n).starts_with('_'));
        Some(if private { Visibility::Private } else { Visibility::Public })
    }
    /// `async` is on the `function_body` after the signature, not on the signature.
    fn is_async(&self, node: Node) -> Option<bool> {
        let body = node.next_named_sibling().filter(|n| n.kind() == "function_body");
        Some(body.is_some_and(|b| b.children(&mut b.walk()).any(|c| c.kind() == "async")))
    }
    fn is_static(&self, node: Node) -> Option<bool> {
        Some(node.kind() == "method_signature" && node.children(&mut node.walk()).any(|c| c.kind() == "static"))
    }
    fn return_type(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        dart_return_type(node, source)
    }
}
