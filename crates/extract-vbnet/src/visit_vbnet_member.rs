//! The VB.NET members the declaration ladder does not name (languages/vbnet.ts:117-144): events and constructors.

use ::extract_base::tree_sitter::{ExtractorContext, NodeExtra};
use ::shared_model::NodeKind;
use ::tree_sitter::Node;

/// An event is a `field` so `RaiseEvent X` / `Handles obj.X` flows have a findable declaration, and a Custom
/// Event's AddHandler / RemoveHandler / RaiseEvent blocks run code that is the event's. `Sub New(...)` lexes as one
/// token with no name field, so a constructor is the method `New`, its body walked under it. True when `node` was
/// one of these.
pub(crate) fn visit_vbnet_member(node: Node, ctx: &mut ExtractorContext) -> bool {
    match node.kind() {
        "event_declaration" | "custom_event_declaration" => {
            let source = ctx.walk_source();
            let event = node
                .child_by_field_name("name")
                .and_then(|name| ctx.create_node(NodeKind::Field, source.node_text(name), node, NodeExtra::default()));
            if let Some(index) = event.filter(|_| node.kind() == "custom_event_declaration") {
                walk_owned_by(node, index, ctx);
            }
            true
        }
        "constructor_declaration" => {
            if let Some(index) = ctx.create_node(NodeKind::Method, "New", node, NodeExtra::default()) {
                walk_owned_by(node, index, ctx);
            }
            true
        }
        _ => false,
    }
}

/// Walks `node` as executable code owned by the node at `index`.
fn walk_owned_by(node: Node, index: usize, ctx: &mut ExtractorContext) {
    let id = ctx.result.nodes[index].id.clone();
    ctx.push_scope(id.clone());
    ctx.visit_function_body(node, &id);
    ctx.pop_scope();
}
