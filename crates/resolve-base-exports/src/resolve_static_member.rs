//! `resolve_static_member`: `Container.member` on a named class import.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use ::shared_model::EdgeKind;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use ::shared_model::ReferenceKind;

const CONTAINERS: [NodeKind; 7] = [
    NodeKind::Class,
    NodeKind::Struct,
    NodeKind::Union,
    NodeKind::Interface,
    NodeKind::Enum,
    NodeKind::Trait,
    NodeKind::Protocol,
];

/// The member of `container` a reference `local.member...` names, where `container` is the class the import `local`
/// resolved to (`import { Foo }`, then `Foo.bar()`). Members carry a `Container::member` qualified name; the lookup is
/// confined to the container's file, which tells same-named classes in other modules apart. A call prefers a callable
/// when several nodes share the name (a static property and a method). `None` when the container owns no members, or
/// the member is not found: the caller then keeps the container itself.
pub fn resolve_static_member(
    container: &Node,
    r: &UnresolvedRef,
    local_name: &str,
    ctx: &dyn ResolutionContext,
) -> Option<Node> {
    if !CONTAINERS.contains(&container.kind) {
        return None;
    }
    let after = r.reference_name.get(local_name.len() + 1..)?;
    let member = after.split('.').next().filter(|m| !m.is_empty())?;
    let candidates: Vec<Node> = ctx
        .get_nodes_by_qualified_name(&format!("{}::{member}", container.qualified_name))
        .into_iter()
        .filter(|n| n.file_path == container.file_path)
        .collect();
    if r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) {
        let callable = candidates
            .iter()
            .find(|n| matches!(n.kind, NodeKind::Method | NodeKind::Function));
        if let Some(callable) = callable {
            return Some(callable.clone());
        }
    }
    candidates.into_iter().next()
}
