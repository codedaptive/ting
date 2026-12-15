//! visitNode's `static_final_declaration` branch, fork 4fdda779 languages/dart.ts:550-579.

use crate::syntax::named_child_of_kind;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use extract_base_context::{ExtractorContext, NodeExtra};
use crate::syntax::initializer_signature;

/// A top-level or class-`static` `const`/`final` is the shared-constant idiom, so it is a `constant` named by its
/// first `identifier`, with `= <initializer>` (100 UTF-16 units at most) as its signature. Its initializer is code
/// the constant runs and names types the constant depends on, so it is walked under the constant's scope.
pub(super) fn extract_dart_constant(node: Node, ctx: &mut ExtractorContext) {
    let Some(name) = named_child_of_kind(node, "identifier") else {
        return;
    };
    let signature = name
        .next_named_sibling()
        .map(|value| ctx.walk_source().node_text(value))
        .filter(|value| !value.is_empty())
        .map(initializer_signature);
    let extra = NodeExtra {
        signature,
        ..NodeExtra::default()
    };
    let name = ctx.walk_source().node_text(name).to_string();
    let Some(index) = ctx.create_node(NodeKind::Constant, &name, node, extra) else {
        return;
    };
    let id = ctx.result.nodes[index].id.clone();
    ctx.push_scope(id.clone());
    ctx.walk_initializer(node, &id);
    ctx.pop_scope();
}
