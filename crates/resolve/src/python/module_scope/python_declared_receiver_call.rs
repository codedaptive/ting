use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared::{Language, Node, NodeKind};

use super::{declared_python_receivers, path_glob_matches};

pub(crate) fn python_declared_receiver_call(
    receiver: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<Option<ResolvedRef>> {
    let rule = declared_python_receivers(ctx)
        .into_iter()
        .find(|entry| entry.receiver == receiver)?;
    let patterns: Vec<_> = rule.files.iter().map(|glob| glob.replace("<name>", method)).collect();
    let mut targets = ctx.get_nodes_by_name(method).into_iter().filter(|node| {
        node.kind == NodeKind::Function
            && node.language == Language::Python
            && node.name == method
            && patterns.iter().any(|glob| path_glob_matches(glob, &node.file_path))
            && module_level(node, ctx)
    });
    match (targets.next(), targets.next()) {
        (Some(target), None) => Some(Some(ResolvedRef::new(r, &target.id, 0.9, ResolvedBy::Declared))),
        _ => Some(None),
    }
}

fn module_level(node: &Node, ctx: &dyn ResolutionContext) -> bool {
    !ctx.get_nodes_in_file(&node.file_path).iter().any(|scope| {
        scope.id != node.id
            && matches!(scope.kind, NodeKind::Class | NodeKind::Function | NodeKind::Method)
            && scope.start_line <= node.start_line
            && scope.end_line >= node.start_line
    })
}
