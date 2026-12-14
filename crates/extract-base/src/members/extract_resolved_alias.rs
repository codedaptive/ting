//! Aggregate aliases create the outer symbol before inheritance and inner members.

use extract_base_context::Walker as _;
use crate::members::{extract_c_member_type_refs, extract_enum_members, extract_go_interface_methods};
use ::shared_model::Language;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use crate::context::{NativeWalker, NodeExtra};
use crate::symbols::{docstring_for, extract_inheritance_for};
use crate::types::extract_go_struct_field_refs;

pub(crate) fn extract_resolved_alias(ctx: &mut NativeWalker, node: Node, name: &str, kind: NodeKind) {
    let output_kind = if kind == NodeKind::Interface {
        ctx.extractor.options().interface_kind.unwrap_or(kind)
    } else {
        kind
    };
    let Some(index) = ctx.create_node(
        output_kind,
        name,
        node,
        NodeExtra {
            docstring: docstring_for(node, ctx),
            is_exported: ctx.extractor.metadata().is_exported(node, &ctx.walk_source()),
            ..Default::default()
        },
    ) else {
        return;
    };
    let owner = ctx.result.nodes[index].id.clone();
    let inner = match kind {
        NodeKind::Enum => node
            .named_children(&mut node.walk())
            .find(|n| ctx.extractor.enum_types().contains(&n.kind())),
        NodeKind::Interface => node.child_by_field_name("type"),
        _ => node.child_by_field_name("type").or_else(|| {
            node.named_children(&mut node.walk()).find(|n| {
                if kind == NodeKind::Union {
                    ctx.extractor.union_types().contains(&n.kind())
                } else {
                    ctx.extractor.struct_types().contains(&n.kind())
                }
            })
        }),
    };
    let Some(inner) = inner else {
        return;
    };
    extract_inheritance_for(ctx, inner, &owner);
    if kind == NodeKind::Interface {
        if ctx.extractor.language() == Language::Go {
            extract_go_interface_methods(ctx, inner, &owner, node);
        }
        return;
    }
    if kind != NodeKind::Enum {
        extract_c_member_type_refs(ctx, inner, index);
    }
    let stack = ctx.node_stack.clone();
    ctx.push_scope(owner.clone());
    if ctx.extractor.language() == Language::Go {
        extract_go_struct_field_refs(ctx, node, &owner);
    }
    let body = if kind == NodeKind::Enum {
        ctx.extractor
            .hooks()
            .resolve_body(inner, ctx.extractor.body_field())
            .or_else(|| inner.child_by_field_name(ctx.extractor.body_field()))
    } else {
        Some(inner.child_by_field_name(ctx.extractor.body_field()).unwrap_or(inner))
    };
    if let Some(body) = body {
        for child in body.named_children(&mut body.walk()) {
            if kind == NodeKind::Enum && ctx.extractor.enum_member_types().contains(&child.kind()) {
                extract_enum_members(ctx, child);
            } else {
                ctx.visit_node(child);
            }
        }
    }
    ctx.node_stack = stack;
}
