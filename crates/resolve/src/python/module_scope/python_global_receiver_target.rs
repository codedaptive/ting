use ::resolve_base::context::ResolutionContext;
use ::resolve_base::python::module_scope::python_binds_locally;
use ::resolve_base::types::{same_language_family, UnresolvedRef};
use ::shared::{Node, NodeKind};

use super::{is_python_module_global, python_global_classes, python_global_members, GlobalTarget};
use crate::python::class_members::{is_python_property, python_members};

pub(crate) fn python_global_receiver_target(
    receiver: &str,
    member: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    call: bool,
) -> GlobalTarget {
    let Some(global) = ctx
        .get_nodes_in_file(&r.file_path)
        .into_iter()
        .find(|n| n.name == receiver && is_python_module_global(n, ctx))
    else {
        return GlobalTarget::NotGlobal;
    };
    if python_binds_locally(receiver, r, ctx, true) || nested_definition_shadows(receiver, r, ctx) {
        return GlobalTarget::NotGlobal;
    }
    let Some((classes, writer_paths)) = python_global_classes(&global, r, ctx) else {
        return GlobalTarget::NoTarget;
    };
    if classes.iter().any(|cls| python_members(cls, member, ctx).is_empty()) {
        return GlobalTarget::NoTarget;
    }
    let mut pool = python_global_members(&classes, member, r, ctx)
        .into_iter()
        .filter(|n| same_language_family(n.language, r.language));
    match (pool.next(), pool.next()) {
        (Some(target), None)
            if matches!(target.kind, NodeKind::Function | NodeKind::Method)
                && (call || target.id != r.from_node_id)
                && !is_python_property(&target, ctx) =>
        {
            GlobalTarget::Node(target, writer_paths)
        }
        _ => GlobalTarget::NoTarget,
    }
}

/// Whether a `def receiver` or `class receiver` sits directly in a function or method around `r`'s line: its
/// innermost enclosing function, method or class (the latest-starting one that starts before it and spans its first
/// line) is one of those (fork name-matcher.ts:1393-1401).
fn nested_definition_shadows(receiver: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    let nodes = ctx.get_nodes_in_file(&r.file_path);
    let scope_kind = |n: &Node| matches!(n.kind, NodeKind::Function | NodeKind::Method | NodeKind::Class);
    let innermost = |n: &Node| {
        nodes
            .iter()
            .filter(|c| c.id != n.id && scope_kind(c) && c.start_line < n.start_line && c.end_line >= n.start_line)
            .fold(None::<&Node>, |best, c| match best {
                Some(b) if b.start_line >= c.start_line => Some(b),
                _ => Some(c),
            })
    };
    nodes.iter().any(|n| {
        n.name == receiver
            && matches!(n.kind, NodeKind::Class | NodeKind::Function)
            && innermost(n).is_some_and(|outer| {
                matches!(outer.kind, NodeKind::Function | NodeKind::Method)
                    && outer.start_line <= r.line
                    && outer.end_line >= r.line
            })
    })
}
