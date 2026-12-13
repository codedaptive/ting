use std::collections::HashSet;

use resolve_syntax::type_reference_edge;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{same_language_family, ResolvedRef, UnresolvedRef};
use shared_model::{Edge, EdgeKind, Language, NodeKind, ReferenceKind};

fn receiver(o: &UnresolvedRef) -> Option<&str> {
    let separator = match (o.reference_kind, o.language) {
        (ReferenceKind::Edge(EdgeKind::Calls), Language::Rust) => "::",
        (ReferenceKind::Edge(EdgeKind::Calls), Language::Python) => ".",
        _ => return None,
    };
    let (name, member) = o.reference_name.split_once(separator)?;
    if member.is_empty() || member.contains(separator) {
        return None;
    }
    if o.language == Language::Rust && matches!(name, "Self" | "self" | "crate" | "super") {
        return None;
    }
    let mut chars = name.chars();
    let first = chars.next()?;
    if first != '_' && !first.is_alphabetic() {
        return None;
    }
    chars.all(|c| c == '_' || c.is_alphanumeric()).then_some(name)
}

fn owner_id(r: &ResolvedRef, ctx: &dyn ResolutionContext) -> Option<String> {
    let name = receiver(&r.original)?;
    let member = ctx.get_node_by_id(&r.target_node_id)?;
    let (owner, _) = member.qualified_name.rsplit_once("::")?;
    if owner.rsplit("::").next()? != name {
        return None;
    }
    let (local, other): (Vec<_>, Vec<_>) = ctx
        .get_nodes_by_name(name)
        .into_iter()
        .filter(|n| n.qualified_name == owner && same_language_family(n.language, r.original.language))
        .filter(|n| {
            matches!(
                n.kind,
                NodeKind::Class
                    | NodeKind::Struct
                    | NodeKind::Enum
                    | NodeKind::Trait
                    | NodeKind::Interface
                    | NodeKind::Union
            )
        })
        .partition(|n| n.file_path == member.file_path);
    let candidates = if local.is_empty() { other } else { local };
    match candidates.as_slice() {
        [ty] => Some(ty.id.clone()),
        _ => None,
    }
}

pub fn owner_type_call_edges(resolved: &[ResolvedRef], ctx: &dyn ResolutionContext) -> Vec<Edge> {
    let mut seen = HashSet::new();
    let mut edges = Vec::new();
    for r in resolved {
        let o = &r.original;
        let Some(id) = owner_id(r, ctx) else { continue };
        if id == r.target_node_id || id == o.from_node_id {
            continue;
        }
        if seen.insert((&o.from_node_id, id.clone(), o.line, o.column)) {
            edges.push(type_reference_edge(o, &id));
        }
    }
    edges
}
