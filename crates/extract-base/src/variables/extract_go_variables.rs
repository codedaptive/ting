//! Group specs own their value fields; short declarations preview their common right side.

use extract_base_context::Walker as _;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use crate::context::{NativeWalker, NodeExtra, WalkedSyntaxIds};
use crate::symbols::docstring_for;
use crate::syntax::initializer_signature;

pub(crate) fn extract_go_variables(ctx: &mut NativeWalker, node: Node) -> WalkedSyntaxIds {
    let mut walked = WalkedSyntaxIds::new();
    let doc = docstring_for(node, ctx);
    let mut specs = Vec::new();
    for child in node.named_children(&mut node.walk()) {
        if child.kind() == "var_spec_list" {
            specs.extend(child.named_children(&mut child.walk()));
        } else {
            specs.push(child);
        }
    }
    for spec in specs.into_iter().filter(|n| matches!(n.kind(), "var_spec" | "const_spec")) {
        let created = spec.named_child(0).filter(|n| n.kind() == "identifier").and_then(|name| {
            ctx.create_node(
                if node.kind() == "const_declaration" {
                    NodeKind::Constant
                } else {
                    NodeKind::Variable
                },
                &ctx.walk_source().node_text(name).to_string(),
                spec,
                NodeExtra {
                    docstring: docstring_for(spec, ctx).or_else(|| doc.clone()),
                    signature: if spec.named_child_count() > 1 {
                        spec.named_child(spec.named_child_count() - 1)
                            .map(|n| initializer_signature(ctx.walk_source().node_text(n)))
                    } else {
                        None
                    },
                    ..Default::default()
                },
            )
        });
        if let Some(value) = spec.child_by_field_name("value") {
            let stack = ctx.node_stack.clone();
            if let Some(index) = created {
                ctx.push_scope(ctx.result.nodes[index].id.clone());
            }
            ctx.visit_function_body(value, "");
            ctx.node_stack = stack;
            if created.is_some() {
                walked.insert(value.id());
            }
        }
    }
    if node.kind() == "short_var_declaration" {
        if let Some(left) = node.child_by_field_name("left") {
            let identifiers: Vec<_> = if left.kind() == "expression_list" {
                left.named_children(&mut left.walk())
                    .filter(|n| n.kind() == "identifier")
                    .collect()
            } else {
                vec![left]
            };
            for name in identifiers {
                ctx.create_node(
                    NodeKind::Variable,
                    &ctx.walk_source().node_text(name).to_string(),
                    node,
                    NodeExtra {
                        docstring: doc.clone(),
                        signature: node
                            .child_by_field_name("right")
                            .map(|n| initializer_signature(ctx.walk_source().node_text(n))),
                        ..Default::default()
                    },
                );
            }
        }
    }
    walked
}
