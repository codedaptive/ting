//! `fallback() ...` and `receive() ...` share one node type; the keyword is an anonymous child
//! (fork solidity.ts:44-55).

use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

pub(crate) fn fallback_receive_name(node: Node, source: &WalkSource<'_>) -> String {
    let mut cursor = node.walk();
    let keyword = node
        .children(&mut cursor)
        .map(|child| source.node_text(child))
        .find(|text| *text == "fallback" || *text == "receive")
        .unwrap_or("fallback");
    keyword.to_string()
}
