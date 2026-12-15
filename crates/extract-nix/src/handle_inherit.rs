//! nix.ts:249-266: `inherit a b;` and `inherit (from) a b;` bind each listed name as a variable.

use super::{inherited_attrs, is_returned_attrset_member, js_trimmed};
use ::extract_base::tree_sitter::{ExtractorContext, NodeExtra};
use ::shared_model::NodeKind;
use ::tree_sitter::Node;

/// A variable for each non-blank inherited attribute, at the attribute; then every other named child (the
/// `(from)` expression) walked.
pub(crate) fn handle_inherit(node: Node, ctx: &mut ExtractorContext) {
    if let Some(attrs) = inherited_attrs(node) {
        let mut cursor = attrs.walk();
        for child in attrs.named_children(&mut cursor) {
            let name = js_trimmed(ctx.walk_source().node_text(child));
            if !name.is_empty() {
                let extra = NodeExtra { is_exported: Some(is_returned_attrset_member(child)), ..NodeExtra::default() };
                ctx.create_node(NodeKind::Variable, name, child, extra);
            }
        }
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        if child.kind() != "inherited_attrs" {
            ctx.visit_from_hook(child);
        }
    }
}
