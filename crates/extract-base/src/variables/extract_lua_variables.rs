//! Lua targets and values are paired by their raw named-child index, including skipped target shapes.

use extract_base_context::Walker as _;
use crate::variables::{extract_lua_function_value, extract_lua_table_functions, lua_assignment_target};
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use crate::context::{NativeWalker, NodeExtra};
use crate::symbols::docstring_for;
use crate::syntax::initializer_signature;

pub(crate) fn extract_lua_variables(ctx: &mut NativeWalker, node: Node) {
    let assignment = node
        .named_children(&mut node.walk())
        .find(|n| n.kind() == "assignment_statement")
        .unwrap_or(node);
    let targets = assignment
        .named_children(&mut assignment.walk())
        .find(|n| n.kind() == "variable_list");
    let values = assignment
        .named_children(&mut assignment.walk())
        .find(|n| n.kind() == "expression_list");
    let Some(targets) = targets else {
        return;
    };
    for (i, target) in targets.named_children(&mut targets.walk()).enumerate() {
        let Some((name, receiver, full_name)) = lua_assignment_target(target, &ctx.walk_source()) else {
            continue;
        };
        let value = values.and_then(|n| n.named_child(i));
        if let Some(function) = value.filter(|n| n.kind() == "function_definition") {
            extract_lua_function_value(ctx, function, &name, receiver.as_deref(), docstring_for(node, ctx));
            continue;
        }
        if let Some(table) = value.filter(|n| n.kind() == "table_constructor") {
            extract_lua_table_functions(ctx, table, &full_name);
        }
        if receiver.is_some() || node.kind() == "assignment_statement" {
            continue;
        }
        ctx.create_node(
            if ctx.extractor.metadata().is_const_in(node, &ctx.walk_source()) {
                NodeKind::Constant
            } else {
                NodeKind::Variable
            },
            &name,
            target,
            NodeExtra {
                docstring: docstring_for(node, ctx),
                signature: value.map(|n| initializer_signature(ctx.walk_source().node_text(n))),
                is_exported: Some(
                    ctx.extractor
                        .metadata()
                        .is_exported(node, &ctx.walk_source())
                        .unwrap_or(false),
                ),
                ..Default::default()
            },
        );
    }
}
