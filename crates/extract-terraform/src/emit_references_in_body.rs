//! The references every expression in a block body makes, nested blocks included, from one node.

use super::{collect_references, named_child_of_kind, push_ref, EmitRefsOptions};
use ::extract_base::tree_sitter::ExtractorContext;
use ::shared_model::EdgeKind;
use ::std::collections::VecDeque;
use ::tree_sitter::Node;

/// Breadth-first over the body as the fork queues it; each `expression` reached is scanned whole and not
/// descended again.
pub(crate) fn emit_references_in_body(body: Node, ctx: &mut ExtractorContext, from: &str, opts: &EmitRefsOptions) {
    let source = ctx.walk_source();
    let skipped = |child: &Node| {
        child.kind() == "attribute"
            && named_child_of_kind(*child, "identifier")
                .is_some_and(|id| opts.skip_top_attrs.contains(&source.node_text(id)))
    };
    let mut cursor = body.walk();
    let mut queue: VecDeque<Node> = body.named_children(&mut cursor).filter(|c| !skipped(c)).collect();
    while let Some(node) = queue.pop_front() {
        if node.kind() != "expression" {
            let mut cursor = node.walk();
            queue.extend(node.named_children(&mut cursor));
            continue;
        }
        for (var_expr, name) in collect_references(node, &source) {
            if !(opts.suppress_scoped && name.contains(':')) {
                push_ref(ctx, from, name, EdgeKind::References, var_expr);
            }
        }
    }
}
