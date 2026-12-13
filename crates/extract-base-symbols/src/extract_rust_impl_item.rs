//! Rust trait edges and method ownership share the AST-scoped implementing-type lookup.

use crate::find_type_in_scope;
use ::shared::EdgeKind;
use ::tree_sitter::Node;
use extract_base_context::ExtractorContext;
use extract_base_markup::bare_ref;

/// Records the trait's full text from the implementing type resolved through lexical/module scopes and uses.
/// Inherent impls have no trait and record nothing; unresolved or not-yet-extracted types record nothing.
/// See find_type_in_scope for the fork's path rules and their deliberate limits.
pub fn extract_rust_impl_item(ctx: &mut ExtractorContext, node: Node) {
    let Some(trait_node) = node.child_by_field_name("trait") else {
        return;
    };
    let Some(type_id) = find_type_in_scope(ctx, node) else {
        return;
    };
    let (line, column) = ctx.position(ctx.layer.start_position(trait_node).row, ctx.layer.start_byte(trait_node));
    ctx.result.unresolved_references.push(bare_ref(
        &type_id,
        ctx.walk_source().node_text(trait_node).to_string(),
        EdgeKind::Implements,
        line,
        column,
    ));
}
