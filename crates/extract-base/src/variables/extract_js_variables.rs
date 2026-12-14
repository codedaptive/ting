//! JavaScript-family declarators preserve the source priority of patterns, functions, components and values.

use extract_base_context::Walker as _;
use crate::variables::{extract_react_component_node, react_component_hoc};
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use crate::context::{NativeWalker, NodeExtra, WalkedSyntaxIds};
use crate::objects::{extract_js_initializer_paths, extract_rtk_hook_bindings};
use crate::symbols::{docstring_for, extract_callable};
use crate::syntax::initializer_signature;

pub(crate) fn extract_js_variables(ctx: &mut NativeWalker, node: Node) -> WalkedSyntaxIds {
    let mut walked = WalkedSyntaxIds::new();
    let exported = ctx
        .extractor
        .metadata()
        .is_exported(node, &ctx.walk_source())
        .unwrap_or(false);
    for child in node
        .named_children(&mut node.walk())
        .filter(|n| n.kind() == "variable_declarator")
    {
        let Some(name) = child.child_by_field_name("name") else {
            continue;
        };
        let value = child.child_by_field_name("value");
        if matches!(name.kind(), "object_pattern" | "array_pattern") {
            if name.kind() == "object_pattern" && value.is_some_and(|n| n.kind() == "identifier") {
                extract_rtk_hook_bindings(ctx, name, exported);
            }
            ctx.visit_function_body(child, "");
            continue;
        }
        if let Some(function) =
            value.filter(|n| matches!(n.kind(), "arrow_function" | "function_expression" | "generator_function"))
        {
            extract_callable(ctx, function, NodeKind::Function, None);
            continue;
        }
        let name = ctx.walk_source().node_text(name);
        let extra = NodeExtra {
            docstring: docstring_for(node, ctx),
            signature: value.map(|n| initializer_signature(ctx.walk_source().node_text(n))),
            is_exported: Some(exported),
            ..Default::default()
        };
        if name.starts_with(|c: char| c.is_ascii_uppercase()) {
            if let Some(value) = value {
                if let Some(inner) = react_component_hoc(value, &ctx.walk_source()) {
                    extract_react_component_node(ctx, name, child, inner, extra);
                    if inner.is_none() {
                        walked.insert(value.id());
                    }
                    continue;
                }
            }
        }
        let index = ctx.create_node(
            if ctx.extractor.metadata().is_const_in(node, &ctx.walk_source()) {
                NodeKind::Constant
            } else {
                NodeKind::Variable
            },
            name,
            child,
            extra,
        );
        if let Some(index) = index {
            ctx.extract_variable_type_annotation_for(child, &ctx.result.nodes[index].id.clone());
        }
        if let Some(value) = value {
            extract_js_initializer_paths(ctx, value, name, index, exported, &mut walked);
        }
    }
    walked
}
