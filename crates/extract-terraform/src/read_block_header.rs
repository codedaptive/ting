//! Every Terraform construct is an HCL `block`; the first identifier names what it is and the labels follow.

use super::{string_lit_value, BlockHeader};
use ::extract_base::tree_sitter::WalkSource;
use ::tree_sitter::Node;

/// `None` when the block's first named child is not an identifier. Labels are the quoted (`string_lit`) or, as
/// HCL allows, unquoted (`identifier`) children after it, up to the first other child (`block_start`).
pub(crate) fn read_block_header(block: Node, source: &WalkSource<'_>) -> Option<BlockHeader> {
    let mut cursor = block.walk();
    let mut named = block.named_children(&mut cursor);
    let first = named.next().filter(|n| n.kind() == "identifier")?;
    let labels = named
        .map_while(|child| match child.kind() {
            "string_lit" => Some(string_lit_value(child, source)),
            "identifier" => Some(source.node_text(child).to_string()),
            _ => None,
        })
        .collect();
    Some(BlockHeader { block_type: source.node_text(first).to_string(), labels })
}
