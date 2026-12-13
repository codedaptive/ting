//! The handler method a Spring route reference names (fork 4fdda779 src/resolution/frameworks/java.ts:735-751).

use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::{EdgeKind, Language, Node, NodeKind, ReferenceKind};

/// For a Java or Kotlin `References` reference from a route registered at the reference's own file and line, the
/// innermost method or function of that name whose span (which starts at its first annotation) holds that line: of
/// several, the latest start, the first indexed on a tie. Position, not nearness, tells it from an overload: under a
/// tall `@Operation` stack the next overload can sit nearer the annotation than the method it annotates (#851).
/// `None` for any other reference, and when no such method is indexed.
pub(crate) fn route_handler_at(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<Node> {
    if r.reference_kind != ReferenceKind::Edge(EdgeKind::References)
        || !matches!(r.language, Language::Java | Language::Kotlin)
        || !r.from_node_id.starts_with(&format!("route:{}:{}:", r.file_path, r.line))
    {
        return None;
    }
    let mut handler: Option<Node> = None;
    for node in ctx.get_nodes_in_file(&r.file_path) {
        if !matches!(node.kind, NodeKind::Method | NodeKind::Function)
            || node.name != r.reference_name
            || node.start_line > r.line
            || node.end_line < r.line
        {
            continue;
        }
        if handler.as_ref().is_none_or(|best| node.start_line > best.start_line) {
            handler = Some(node);
        }
    }
    handler
}
