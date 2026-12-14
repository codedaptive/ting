//! Anonymous construction bodies own their overriding methods (f2b04c92 tree-sitter.ts:6977-7041).

use extract_base_context::Walker as _;
use ::shared_model::EdgeKind;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use crate::calls::instantiation_target;
use crate::context::{NativeWalker, NodeExtra};
use crate::markup::bare_ref;

pub fn extract_anonymous_class(ctx: &mut NativeWalker, node: Node) -> bool {
    let Some(body) = (0..node.named_child_count())
        .filter_map(|i| node.named_child(i))
        .find(|n| matches!(n.kind(), "class_body" | "declaration_list"))
    else {
        return false;
    };
    let (name, syntax) =
        instantiation_target(node, &ctx.walk_source(), ctx.extractor.language()).unwrap_or_else(|| ("Object".into(), node));
    let (line, _) = ctx.position(ctx.layer.start_position(node).row, ctx.layer.start_byte(node));
    let Some(index) = ctx.create_node(NodeKind::Class, &format!("<{name}$anon@{line}>"), node, NodeExtra::default()) else {
        return true;
    };
    let id = ctx.result.nodes[index].id.clone();
    let (line, column) = ctx.position(ctx.layer.start_position(syntax).row, ctx.layer.start_byte(syntax));
    // The pinned anonymous-class branch writes its supertype's zero-based row, unlike ordinary refs.
    ctx.result
        .unresolved_references
        .push(bare_ref(&id, name, EdgeKind::Extends, line.saturating_sub(1), column));
    ctx.push_scope(id);
    let mut cursor = body.walk();
    for member in body.named_children(&mut cursor) {
        ctx.visit_node(member);
    }
    ctx.pop_scope();
    true
}
