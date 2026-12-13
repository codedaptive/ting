//! The one subclass of a Python class that defines a method.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use shared_model::{Language, Node, NodeKind};

use resolve_python_globals::python_derives_from;

/// A base-typed attribute can hold a subclass-only method (fork `pythonSubclassMethod`,
/// name-matcher.ts:28520-28535): the Python methods named `method` whose class (a class node of the method's file
/// with qualified name `<class>::<method>`) derives from `cls` (`python_derives_from`). Exactly one such method is
/// `r`'s instance-method resolution at 0.8; none or several give nothing, so unrelated same-name methods never win.
pub fn python_subclass_method(
    cls: &Node,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<ResolvedRef> {
    let descendants: Vec<Node> = ctx
        .get_nodes_by_name(method)
        .into_iter()
        .filter(|m| m.kind == NodeKind::Method && m.language == Language::Python)
        .filter(|m| {
            ctx.get_nodes_in_file(&m.file_path)
                .iter()
                .find(|c| c.kind == NodeKind::Class && m.qualified_name == format!("{}::{method}", c.qualified_name))
                .is_some_and(|parent| python_derives_from(parent, cls, r, ctx))
        })
        .collect();
    match descendants.as_slice() {
        [only] => Some(ResolvedRef::new(r, &only.id, 0.8, ResolvedBy::InstanceMethod)),
        _ => None,
    }
}
