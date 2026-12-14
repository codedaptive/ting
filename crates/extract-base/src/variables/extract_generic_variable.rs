//! Generic declarations mint direct bindings; only Rust executes the value field in this path.

use extract_base_context::Walker as _;
use ::shared_model::Language;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use crate::context::{NativeWalker, NodeExtra, WalkedSyntaxIds};
use crate::symbols::{docstring_for, extract_name, rust_item_owner};

pub(crate) fn extract_generic_variable(ctx: &mut NativeWalker, node: Node) -> WalkedSyntaxIds {
    let mut walked = WalkedSyntaxIds::new();
    let rust = ctx.extractor.language() == Language::Rust;
    let owner = if rust { rust_item_owner(ctx, node) } else { None };
    let mut declared = None;
    for child in node
        .named_children(&mut node.walk())
        .filter(|n| matches!(n.kind(), "identifier" | "variable_declarator"))
    {
        let name = if child.kind() == "identifier" {
            ctx.walk_source().node_text(child).to_string()
        } else {
            extract_name(child, ctx)
        };
        if name.is_empty() || name == "<anonymous>" {
            continue;
        }
        let index = ctx.create_node(
            if ctx.extractor.metadata().is_const_in(node, &ctx.walk_source()) {
                NodeKind::Constant
            } else {
                NodeKind::Variable
            },
            &name,
            child,
            NodeExtra {
                docstring: docstring_for(node, ctx),
                is_exported: Some(
                    ctx.extractor
                        .metadata()
                        .is_exported(node, &ctx.walk_source())
                        .unwrap_or(false),
                ),
                qualified_name: owner.as_ref().map(|owner| format!("{owner}::{name}")),
                ..Default::default()
            },
        );
        if node
            .child_by_field_name("name")
            .is_some_and(|n| ctx.layer.start_byte(n) == ctx.layer.start_byte(child))
        {
            declared = index;
        }
    }
    if rust {
        if let Some(value) = node.child_by_field_name("value") {
            let stack = ctx.node_stack.clone();
            if let Some(index) = declared {
                ctx.push_scope(ctx.result.nodes[index].id.clone());
            }
            ctx.visit_function_body(value, "");
            ctx.node_stack = stack;
            if declared.is_some() {
                walked.insert(value.id());
            }
        }
    }
    walked
}
