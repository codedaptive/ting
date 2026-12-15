//! A `locals` block: every attribute is its own constant, `local.<key>`, referencing what its value names.

use super::{collect_references, named_child_of_kind, push_ref};
use ::extract_base::tree_sitter::ExtractorContext;
use ::extract_base::tree_sitter::NodeExtra;
use ::shared_model::EdgeKind;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;

pub(crate) fn emit_locals(body: Option<Node>, ctx: &mut ExtractorContext) {
    let Some(body) = body else {
        return;
    };
    let source = ctx.walk_source();
    let mut cursor = body.walk();
    for attr in body.named_children(&mut cursor).filter(|c| c.kind() == "attribute") {
        let Some(id) = named_child_of_kind(attr, "identifier") else {
            continue;
        };
        let name = source.node_text(id);
        let extra = NodeExtra {
            qualified_name: Some(format!("local.{name}")),
            signature: Some(format!("local.{name}")),
            ..NodeExtra::default()
        };
        let Some(index) = ctx.create_node(NodeKind::Constant, name, attr, extra) else {
            continue;
        };
        let Some(expr) = named_child_of_kind(attr, "expression") else {
            continue;
        };
        let local_id = ctx.result.nodes[index].id.clone();
        ctx.push_scope(local_id.clone());
        for (var_expr, reference) in collect_references(expr, &source) {
            push_ref(ctx, &local_id, reference, EdgeKind::References, var_expr);
        }
        ctx.pop_scope();
    }
}
