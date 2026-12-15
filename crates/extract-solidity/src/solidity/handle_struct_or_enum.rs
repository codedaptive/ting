//! Structs and enums hold their members as direct children with no `body` field, which the walker's struct and
//! enum extraction requires, so the hook creates the node and walks every named child but the name
//! (fork solidity.ts:199-220).

use ::extract_base::tree_sitter::ExtractorContext;
use ::extract_base::tree_sitter::NodeExtra;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;

pub(crate) fn handle_struct_or_enum(node: Node, ctx: &mut ExtractorContext) {
    let Some(name) = node.child_by_field_name("name") else {
        return;
    };
    let source = ctx.walk_source();
    let kind = if node.kind() == "struct_declaration" {
        NodeKind::Struct
    } else {
        NodeKind::Enum
    };
    let Some(index) = ctx.create_node(kind, source.node_text(name), node, NodeExtra::default()) else {
        return;
    };
    ctx.push_scope(ctx.result.nodes[index].id.clone());
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor).filter(|child| *child != name) {
        ctx.visit_from_hook(child);
    }
    ctx.pop_scope();
}
