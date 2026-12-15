//! `provider = aws.east` (or bare `provider = google-beta`) in a resource or data block selects a provider
//! configuration: reference `provider.aws.east`, not a resource named `aws.east`.

use super::{named_child_of_kind, provider_selection_from_expr, push_ref};
use ::extract_base::tree_sitter::ExtractorContext;
use ::shared_model::EdgeKind;
use ::tree_sitter::Node;

/// Only the body's first `provider` attribute is read; the reference sits on that attribute.
pub(crate) fn emit_provider_selection_ref(body: Node, ctx: &mut ExtractorContext, from: &str) {
    let source = ctx.walk_source();
    let mut cursor = body.walk();
    let attr = body.named_children(&mut cursor).find(|c| {
        c.kind() == "attribute" && named_child_of_kind(*c, "identifier").is_some_and(|id| source.node_text(id) == "provider")
    });
    let Some(attr) = attr else {
        return;
    };
    let selected = named_child_of_kind(attr, "expression").and_then(|expr| provider_selection_from_expr(expr, &source));
    if let Some(selection) = selected {
        push_ref(ctx, from, format!("provider.{selection}"), EdgeKind::References, attr);
    }
}
