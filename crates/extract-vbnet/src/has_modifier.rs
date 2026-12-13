//! VB keywords are case-insensitive, so a member's modifiers are matched in any case (languages/vbnet.ts:16-23).

use ::tree_sitter::Node;
use ::extract_base::tree_sitter::WalkSource;

/// Whether one of `node`'s `member_modifier` children is `keyword` in any case: `PUBLIC SHARED` is `Shared`.
pub(crate) fn has_modifier(node: Node, source: &WalkSource<'_>, keyword: &str) -> bool {
    let mut cursor = node.walk();
    let found = node
        .children(&mut cursor)
        .any(|child| child.kind() == "member_modifier" && source.node_text(child).eq_ignore_ascii_case(keyword));
    found
}
