//! Property metadata does not execute accessors or initializers.

use extract_base_context::Walker as _;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use crate::context::{ExtractedNodeIndex, NativeWalker, NodeExtra};
use crate::symbols::{docstring_for, extract_decorators};
use crate::types::extract_type_annotations_for;

pub(crate) fn extract_property(ctx: &mut NativeWalker, node: Node) -> Option<ExtractedNodeIndex> {
    let hook = ctx.extractor.hooks().property_name(node, &ctx.walk_source());
    let mut cursor = node.walk();
    let name = match hook {
        Some(name) => name,
        None => {
            let syntax = node
                .child_by_field_name("name")
                .or_else(|| node.child_by_field_name("property"))
                .or_else(|| node.named_children(&mut cursor).find(|n| n.kind() == "identifier"))?;
            ctx.walk_source().node_text(syntax).to_string()
        }
    };
    if name.is_empty() {
        return None;
    }
    let ty = if matches!(
        node.kind(),
        "public_field_definition" | "field_definition" | "property_signature"
    ) {
        node.child_by_field_name("type")
    } else {
        node.named_children(&mut cursor).find(|n| {
            !matches!(
                n.kind(),
                "modifier" | "modifiers" | "identifier" | "accessor_list" | "accessors" | "equals_value_clause"
            )
        })
    };
    let ty = ty.map(|n| {
        ctx.walk_source()
            .node_text(n)
            .strip_prefix(':')
            .unwrap_or(ctx.walk_source().node_text(n))
            .trim_start()
    });
    let index = ctx.create_node(
        NodeKind::Property,
        &name,
        node,
        NodeExtra {
            docstring: docstring_for(node, ctx),
            signature: Some(
                ty.filter(|s| !s.is_empty())
                    .map_or_else(|| name.clone(), |ty| format!("{ty} {name}")),
            ),
            visibility: ctx.extractor.metadata().visibility_in(node, &ctx.walk_source()),
            is_static: Some(
                ctx.extractor
                    .metadata()
                    .is_static_in(node, &ctx.walk_source())
                    .unwrap_or(false),
            ),
            ..Default::default()
        },
    )?;
    extract_decorators(ctx, node, index);
    extract_type_annotations_for(ctx, node, &ctx.result.nodes[index].id.clone());
    Some(index)
}
