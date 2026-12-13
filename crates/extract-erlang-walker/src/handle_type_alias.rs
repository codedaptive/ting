//! Erlang type expressions are syntax-only and must not mint calls to their type constructors.

use super::{atom_text, collapsed_text};
use ::extract_base::tree_sitter::ExtractorContext;
use ::extract_base::tree_sitter::NodeExtra;
use ::shared::NodeKind;
use ::tree_sitter::Node;

pub(crate) fn handle_type_alias(node: Node, ctx: &mut ExtractorContext) {
    let name = node.child_by_field_name("name").and_then(|n| n.child_by_field_name("name"));
    if let Some(name) = name {
        ctx.create_node(
            NodeKind::TypeAlias,
            &atom_text(name, &ctx.walk_source()),
            node,
            NodeExtra { signature: Some(collapsed_text(ctx.walk_source().node_text(node), 200)), ..NodeExtra::default() },
        );
    }
}
