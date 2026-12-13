//! Record fields are direct children; their types and defaults are consumed, not walked as executable calls.

use super::{atom_text, collapsed_text};
use ::extract_base::tree_sitter::filtered_docstring;
use ::extract_base::tree_sitter::ExtractorContext;
use ::extract_base::tree_sitter::NodeExtra;
use ::extract_base::tree_sitter::WalkerOptions;
use ::shared::NodeKind;
use ::tree_sitter::Node;

pub(crate) fn handle_record_decl(node: Node, ctx: &mut ExtractorContext) {
    let Some(name) = node.child_by_field_name("name") else {
        return;
    };
    let extra = NodeExtra {
        docstring: filtered_docstring(node, &ctx.walk_source(), &WalkerOptions::default()),
        signature: Some(collapsed_text(ctx.walk_source().node_text(node), 300)),
        ..NodeExtra::default()
    };
    let Some(index) = ctx.create_node(NodeKind::Struct, &atom_text(name, &ctx.walk_source()), node, extra) else {
        return;
    };
    ctx.push_scope(ctx.result.nodes[index].id.clone());
    let mut cursor = node.walk();
    for field in node.named_children(&mut cursor).filter(|n| n.kind() == "record_field") {
        if let Some(name) = field.child_by_field_name("name") {
            ctx.create_node(NodeKind::Field, &atom_text(name, &ctx.walk_source()), field, NodeExtra::default());
        }
    }
    ctx.pop_scope();
}
