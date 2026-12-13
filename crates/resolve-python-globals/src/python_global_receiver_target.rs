//! What `receiver.member` reaches through a Python module-level instance.

use resolve_base_model::context::ResolutionContext;
use resolve_base_python::module_scope::python_binds_locally;
use resolve_base_model::types::{same_language_family, UnresolvedRef};
use shared_model::{Node, NodeKind};

use crate::is_python_module_global::is_python_module_global;
use crate::python_external_writes::python_external_writes;
use crate::python_global_classes::python_global_classes;
use crate::python_global_members::python_global_members;
use crate::python_own_global_writes::python_own_global_writes;
use crate::global_target::GlobalTarget;
use resolve_call_syntax::is_python_property;
use resolve_python_builtins::python_members;

/// What `receiver.member` at `r` reaches through a module-level instance of `r`'s file, `_svc = SceneService()` then
/// `_svc.delete(obj)` (fork `pythonGlobalReceiverTarget`, name-matcher.ts:1387-1414, without its memo).
/// `NotGlobal` when the file has no module global of that name (`is_python_module_global`), or where `r` is a
/// parameter, a local or an import binds it (`python_binds_locally`), or a `def`/`class` of that name written
/// directly in a function around `r` does. Otherwise `NoTarget` unless every class the global can hold
/// (`python_global_classes`) has or inherits the member and `python_global_members` gives one node of `r`'s language
/// family: a function or method, not a property, and not the referring node itself unless `call` (a call through
/// the global may be recursion). Its own module leaving the type unknown, or `r`'s file being a test writer of it,
/// is `NoTarget` too; the writer check is kept for parity and cannot hold here, as `r`'s file is the global's own and
/// writers are other files.
pub fn python_global_receiver_target(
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
    if python_own_global_writes(&global, ctx).is_none()
        || python_external_writes(&global, ctx).writers.contains(&r.file_path)
    {
        return GlobalTarget::NoTarget;
    }
    let Some(classes) = python_global_classes(&global, r, ctx) else {
        return GlobalTarget::NoTarget;
    };
    // A class without the member (a base from outside the project may supply it) leaves it unknown.
    if classes.iter().any(|cls| python_members(cls, member, ctx).is_empty()) {
        return GlobalTarget::NoTarget;
    }
    let mut pool = python_global_members(&global, member, r, ctx)
        .into_iter()
        .filter(|n| same_language_family(n.language, r.language));
    match (pool.next(), pool.next()) {
        (Some(target), None)
            if matches!(target.kind, NodeKind::Function | NodeKind::Method)
                && (call || target.id != r.from_node_id)
                && !is_python_property(target.language, target.kind, target.start_line, || ctx.read_lines(&target.file_path)) =>
        {
            GlobalTarget::Node(target)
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
