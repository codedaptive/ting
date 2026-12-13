//! nix.ts:243-247: a lambda that is not a binding's value declares nothing; only its body is walked.

use ::extract_base::tree_sitter::ExtractorContext;
use ::tree_sitter::Node;

/// Walks `node`'s last named child (its body), skipping the parameters.
pub(crate) fn handle_function_expression(node: Node, ctx: &mut ExtractorContext) {
    if let Some(body) = node.named_child_count().checked_sub(1).and_then(|last| node.named_child(last)) {
        ctx.visit_from_hook(body);
    }
}
