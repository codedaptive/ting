//! Enum member names from one member node, returning the first created (f2b04c92 tree-sitter.ts:3043-3076).

use extract_base_context::Walker as _;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use crate::context::{ExtractedNodeIndex, NativeWalker, NodeExtra};

/// One `name` field mints one member spanning the node; a Swift multi-case entry (`case put, delete`) has
/// one `name` per case and each case spans its own name. Without a name field, every identifier child is a
/// member, and a childless node is its own name. Members are contained by the active enum owner.
pub(crate) fn extract_enum_members(ctx: &mut NativeWalker, node: Node) -> Option<ExtractedNodeIndex> {
    let mut cursor = node.walk();
    let names: Vec<Node> = node.children_by_field_name("name", &mut cursor).collect();
    if let [name] = names[..] {
        return create_enum_member(ctx, name, node);
    }
    if !names.is_empty() {
        return names
            .into_iter()
            .map(|name| create_enum_member(ctx, name, name))
            .reduce(|first, created| first.or(created))
            .flatten();
    }
    let mut cursor = node.walk();
    let identifiers: Vec<Node> = node
        .named_children(&mut cursor)
        .filter(|c| matches!(c.kind(), "simple_identifier" | "identifier" | "property_identifier"))
        .collect();
    if identifiers.is_empty() {
        return if node.named_child_count() == 0 {
            create_enum_member(ctx, node, node)
        } else {
            None
        };
    }
    identifiers
        .into_iter()
        .map(|identifier| create_enum_member(ctx, identifier, identifier))
        .reduce(|first, created| first.or(created))
        .flatten()
}

fn create_enum_member(ctx: &mut NativeWalker, name: Node, span: Node) -> Option<ExtractedNodeIndex> {
    let text = ctx.walk_source().node_text(name).to_string();
    ctx.create_node(NodeKind::EnumMember, &text, span, NodeExtra::default())
}
