//! dartPrevNamed, fork 4fdda779 languages/dart.ts:142-156.

use ::tree_sitter::Node;

/// The named sibling before `node`, past any comments. A Dart member chain is an identifier followed by sibling
/// selectors, and the grammar keeps a comment as a sibling wherever it is written, so in `tester //` + newline +
/// `.state(…)` the comment, not `tester`, is right before the `.state` selector.
pub fn dart_prev_named(node: Node) -> Option<Node> {
    let mut prev = node.prev_named_sibling();
    while let Some(p) = prev.filter(|p| matches!(p.kind(), "comment" | "documentation_comment")) {
        prev = p.prev_named_sibling();
    }
    prev
}
