//! Field declarators share outer metadata, but own their executable initializer roots.

use extract_base_context::Walker as _;
use crate::members::extract_target_typed_new;
use ::shared_model::Language;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use crate::context::{NativeWalker, NodeExtra, WalkedSyntaxIds};
use crate::symbols::{docstring_for, extract_decorators};
use crate::types::extract_type_annotations_for;

pub(crate) fn extract_field(ctx: &mut NativeWalker, node: Node) -> WalkedSyntaxIds {
    let mut walked = WalkedSyntaxIds::new();
    let mut cursor = node.walk();
    let wrapper = node.named_children(&mut cursor).find(|n| n.kind() == "variable_declaration");
    let mut declarators: Vec<_> = node
        .named_children(&mut cursor)
        .filter(|n| n.kind() == "variable_declarator")
        .collect();
    if declarators.is_empty() {
        if let Some(wrapper) = wrapper {
            declarators = wrapper
                .named_children(&mut cursor)
                .filter(|n| n.kind() == "variable_declarator")
                .collect();
        }
    }
    let kind = if matches!(ctx.extractor.language(), Language::Java | Language::Csharp)
        && ctx.extractor.metadata().is_const_in(node, &ctx.walk_source())
    {
        NodeKind::Constant
    } else {
        NodeKind::Field
    };
    if declarators.is_empty() {
        let elements: Vec<_> = node
            .named_children(&mut cursor)
            .filter(|n| n.kind() == "property_element")
            .collect();
        if !elements.is_empty() {
            let ty = node.named_children(&mut cursor).find(|n| {
                !matches!(
                    n.kind(),
                    "visibility_modifier" | "static_modifier" | "readonly_modifier" | "property_element" | "var_modifier"
                )
            });
            for elem in elements {
                let name = elem
                    .named_children(&mut cursor)
                    .find(|n| n.kind() == "variable_name")
                    .and_then(|n| n.named_children(&mut n.walk()).find(|n| n.kind() == "name"));
                if let Some(name) = name {
                    let name = ctx.walk_source().node_text(name);
                    let signature = ty.map_or_else(
                        || format!("${name}"),
                        |ty| format!("{} ${name}", ctx.walk_source().node_text(ty)),
                    );
                    ctx.create_node(NodeKind::Field, name, elem, field_extra(ctx, node, Some(signature)));
                }
            }
            return walked;
        }
        let name = node
            .child_by_field_name("name")
            .or_else(|| node.named_children(&mut cursor).find(|n| n.kind() == "identifier"));
        if let Some(name) = name {
            ctx.create_node(
                kind,
                &ctx.walk_source().node_text(name).to_string(),
                node,
                field_extra(ctx, node, None),
            );
        }
        return walked;
    }
    let ty = wrapper.unwrap_or(node).named_children(&mut cursor).find(|n| {
        !matches!(
            n.kind(),
            "modifiers" | "modifier" | "variable_declarator" | "variable_declaration" | "marker_annotation" | "annotation"
        )
    });
    for decl in declarators {
        let name = decl
            .child_by_field_name("name")
            .or_else(|| decl.named_children(&mut cursor).find(|n| n.kind() == "identifier"));
        let Some(name) = name else {
            continue;
        };
        let name = ctx.walk_source().node_text(name);
        let signature = ty.map_or_else(
            || name.to_string(),
            |ty| format!("{} {name}", ctx.walk_source().node_text(ty)),
        );
        let Some(index) = ctx.create_node(kind, name, decl, field_extra(ctx, node, Some(signature))) else {
            continue;
        };
        extract_decorators(ctx, node, index);
        extract_type_annotations_for(ctx, node, &ctx.result.nodes[index].id.clone());
        let value = if matches!(ctx.extractor.language(), Language::Csharp | Language::Vbnet) {
            Some(decl)
        } else {
            decl.child_by_field_name("value")
        };
        if let Some(value) = value {
            let stack = ctx.node_stack.clone();
            ctx.push_scope(ctx.result.nodes[index].id.clone());
            extract_target_typed_new(
                ctx,
                decl.named_child(decl.named_child_count().saturating_sub(1)),
                wrapper.and_then(|n| n.child_by_field_name("type")),
            );
            walked.insert(value.id());
            ctx.visit_function_body(value, "");
            ctx.node_stack = stack;
        }
    }
    walked
}

fn field_extra(ctx: &NativeWalker, node: Node, signature: Option<String>) -> NodeExtra {
    NodeExtra {
        docstring: docstring_for(node, ctx),
        signature,
        visibility: ctx.extractor.metadata().visibility_in(node, &ctx.walk_source()),
        is_static: Some(
            ctx.extractor
                .metadata()
                .is_static_in(node, &ctx.walk_source())
                .unwrap_or(false),
        ),
        ..Default::default()
    }
}
