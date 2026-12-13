//! `node_text`: the source text a parse-tree node spans.

use ::tree_sitter::Node;

/// The text of `node` in `content`, the content the tree was parsed from; empty for a range that is not a char
/// boundary pair of `content`, so no position panics.
pub(super) fn node_text<'c>(node: Node, content: &'c str) -> &'c str {
    content.get(node.byte_range()).unwrap_or_default()
}
