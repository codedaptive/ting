//! A behaviour attribute implements the named callback contract from the current module namespace.

use super::atom_text;
use ::extract_base::tree_sitter::ExtractorContext;
use ::shared::EdgeKind;
use ::tree_sitter::Node;

pub(crate) fn handle_behaviour(node: Node, ctx: &mut ExtractorContext) {
    if let Some(name) = node.child_by_field_name("name") {
        ctx.add_ref(atom_text(name, &ctx.walk_source()), EdgeKind::Implements, node);
    }
}
