//! `providers = { aws = aws.east, aws.dns = aws }` in a module block maps the child module's provider slots (the
//! keys) to this scope's provider configurations (the values): reference each value.

use super::{named_child_of_kind, provider_selection_from_expr, push_ref};
use ::extract_base::tree_sitter::ExtractorContext;
use ::shared_model::EdgeKind;
use ::std::collections::VecDeque;
use ::tree_sitter::Node;

/// Only the body's first `providers` attribute is read. Its `object_elem`s are found breadth-first and not
/// descended; each value that is a provider address gives a reference on its element.
pub(crate) fn emit_module_providers_refs(body: Node, ctx: &mut ExtractorContext, from: &str) {
    let source = ctx.walk_source();
    let mut cursor = body.walk();
    let attr = body.named_children(&mut cursor).find(|c| {
        c.kind() == "attribute"
            && named_child_of_kind(*c, "identifier").is_some_and(|id| source.node_text(id) == "providers")
    });
    let mut queue: VecDeque<Node> = attr.into_iter().collect();
    while let Some(node) = queue.pop_front() {
        if node.kind() != "object_elem" {
            let mut cursor = node.walk();
            queue.extend(node.named_children(&mut cursor));
            continue;
        }
        let value = node.child_by_field_name("val");
        if let Some(selection) = value.and_then(|val| provider_selection_from_expr(val, &source)) {
            push_ref(ctx, from, format!("provider.{selection}"), EdgeKind::References, node);
        }
    }
}
