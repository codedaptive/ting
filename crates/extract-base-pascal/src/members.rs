use crate::pascal_named_child;
use ::shared::NodeKind;
use ::tree_sitter::Node;
use extract_base_context::{ExtractorContext, NodeExtra};

/// A constant node whose signature is its `defaultValue` as written (`= 3`), when it has one.
pub(crate) fn extract_pascal_const(ctx: &mut ExtractorContext, node: Node) {
    let Some(name) = node.child_by_field_name("name") else {
        return;
    };
    let name = ctx.walk_source().node_text(name);
    let signature = pascal_named_child(node, "defaultValue").map(|value| ctx.walk_source().node_text(value).to_string());
    ctx.create_node(
        NodeKind::Constant,
        name,
        node,
        NodeExtra {
            signature,
            ..NodeExtra::default()
        },
    );
}

/// A `declProp` becomes a property node and a `declField` a field node, each with the visibility the hooks read.
pub(crate) fn extract_pascal_member(ctx: &mut ExtractorContext, node: Node) {
    let Some(name) = node.child_by_field_name("name") else {
        return;
    };
    let kind = if node.kind() == "declProp" {
        NodeKind::Property
    } else {
        NodeKind::Field
    };
    let visibility = ctx.extractor.metadata().visibility_in(node, &ctx.walk_source());
    let name = ctx.walk_source().node_text(name);
    ctx.create_node(
        kind,
        name,
        node,
        NodeExtra {
            visibility,
            ..NodeExtra::default()
        },
    );
}

/// One variable node per named `declVar` of a `declVars` section.
pub(crate) fn extract_pascal_vars(ctx: &mut ExtractorContext, node: Node) {
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        if child.kind() != "declVar" {
            continue;
        }
        if let Some(name) = child.child_by_field_name("name") {
            let name = ctx.walk_source().node_text(name);
            ctx.create_node(NodeKind::Variable, name, child, NodeExtra::default());
        }
    }
}
