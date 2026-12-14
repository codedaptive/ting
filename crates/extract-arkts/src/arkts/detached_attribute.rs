//! Shape 3 of the ArkTS call branch, fork 4fdda779 tree-sitter.ts:5889-5909.

use super::emit_attribute::emit_attribute;
use extract_base_context::ExtractorContext;
use ::tree_sitter::Node;

/// A nested component's chain that starts on the line after its closing `}`: the grammar detaches each segment into
/// a `leading_dot_expression` holding only the attribute's identifier, with its arguments as the next statement's
/// `parenthesized_expression`. A wrapper around a call chain (the proper form, as in `@Extend` bodies) emits nothing
/// here: the walk reaches its calls.
pub(crate) fn detached_attribute(node: Node, ctx: &mut ExtractorContext) {
    let Some(name) = node.named_child(0).filter(|only| node.named_child_count() == 1 && only.kind() == "identifier")
    else {
        return;
    };
    let args = node
        .parent()
        .and_then(|statement| statement.next_named_sibling())
        .and_then(|next| next.named_child(0))
        .filter(|paren| paren.kind() == "parenthesized_expression");
    emit_attribute(name, args, ctx);
}
