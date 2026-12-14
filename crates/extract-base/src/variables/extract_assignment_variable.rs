//! Python and Ruby bind only plain names; Python executes every right side under its selected owner.

use extract_base_context::Walker as _;
use ::shared_model::Language;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use crate::context::{NativeWalker, NodeExtra, WalkedSyntaxIds};
use crate::symbols::docstring_for;
use crate::syntax::initializer_signature;

pub(crate) fn extract_assignment_variable(ctx: &mut NativeWalker, node: Node) -> WalkedSyntaxIds {
    let mut walked = WalkedSyntaxIds::new();
    let left = node.child_by_field_name("left").or_else(|| node.named_child(0));
    let right = node.child_by_field_name("right").or_else(|| node.named_child(1));
    let assigned = left
        .filter(|n| matches!(n.kind(), "identifier" | "constant"))
        .and_then(|left| {
            ctx.create_node(
                if ctx.extractor.metadata().is_const_in(node, &ctx.walk_source()) {
                    NodeKind::Constant
                } else {
                    NodeKind::Variable
                },
                &ctx.walk_source().node_text(left).to_string(),
                node,
                NodeExtra {
                    docstring: docstring_for(node, ctx),
                    signature: right.map(|n| initializer_signature(ctx.walk_source().node_text(n))),
                    ..Default::default()
                },
            )
        });
    if ctx.extractor.language() == Language::Python {
        if let Some(right) = right {
            let stack = ctx.node_stack.clone();
            if let Some(index) = assigned {
                ctx.push_scope(ctx.result.nodes[index].id.clone());
            }
            ctx.visit_function_body(right, "");
            ctx.node_stack = stack;
            if assigned.is_some() {
                walked.insert(right.id());
            }
        }
    }
    walked
}
