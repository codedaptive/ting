//! A macro owns its replacement's calls once; uses connect through the constant rather than duplicate its body.

use super::collapsed_text;
use ::extract_base::tree_sitter::ExtractorContext;
use ::extract_base::tree_sitter::NodeExtra;
use ::shared::NodeKind;
use ::tree_sitter::Node;

pub(crate) fn handle_pp_define(node: Node, ctx: &mut ExtractorContext) {
    let Some(name) = node.child_by_field_name("lhs").and_then(|n| n.child_by_field_name("name")) else {
        return;
    };
    let Some(index) = ctx.create_node(
        NodeKind::Constant,
        ctx.walk_source().node_text(name),
        node,
        NodeExtra { signature: Some(collapsed_text(ctx.walk_source().node_text(node), 200)), ..NodeExtra::default() },
    ) else {
        return;
    };
    if let Some(replacement) = node.child_by_field_name("replacement") {
        let id = ctx.result.nodes[index].id.clone();
        ctx.push_scope(id.clone());
        ctx.visit_function_body(replacement, &id);
        ctx.pop_scope();
    }
}
