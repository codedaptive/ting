//! Contracts, libraries and interfaces (fork solidity.ts:158-197). Their `inheritance_specifier`s sit beside the
//! body, where the walker's inheritance pass does not look, so the hook creates the node, adds one `extends` per
//! ancestor (`is` covers both extends and implements; the resolver reclassifies by target kind) and walks the body.

use super::inheritance_ancestors;
use ::extract_base::tree_sitter::ExtractorContext;
use ::extract_base::tree_sitter::NodeExtra;
use ::shared_model::EdgeKind;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;

/// False when the declaration has no name, leaving it to the walker's own dispatch, as the fork does.
pub(crate) fn handle_container(node: Node, ctx: &mut ExtractorContext) -> bool {
    let Some(name) = node.child_by_field_name("name") else {
        return false;
    };
    let source = ctx.walk_source();
    let kind = if node.kind() == "interface_declaration" {
        NodeKind::Interface
    } else {
        NodeKind::Class
    };
    let Some(index) = ctx.create_node(kind, source.node_text(name), node, NodeExtra::default()) else {
        return true;
    };
    ctx.push_scope(ctx.result.nodes[index].id.clone());
    for ancestor in inheritance_ancestors(node, &source) {
        ctx.add_ref(ancestor, EdgeKind::Extends, node);
    }
    if let Some(body) = node.child_by_field_name("body") {
        let mut cursor = body.walk();
        for child in body.named_children(&mut cursor) {
            ctx.visit_from_hook(child);
        }
    }
    ctx.pop_scope();
    true
}
