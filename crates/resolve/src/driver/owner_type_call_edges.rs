use std::collections::HashSet;

use crate::type_name_position::type_name_position;
use crate::type_reference_edge::type_reference_edge;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::{same_language_family, ResolvedRef, UnresolvedRef};
use ::shared::{Edge, EdgeKind, Language, NodeKind, ReferenceKind};

fn receiver(o: &UnresolvedRef) -> Option<(&str, &str, &str)> {
    let separator = match (o.reference_kind, o.language) {
        (ReferenceKind::Edge(EdgeKind::Calls), Language::Rust) => "::",
        (ReferenceKind::Edge(EdgeKind::Calls), Language::Python) => ".",
        _ => return None,
    };
    let (written, member) = o.reference_name.rsplit_once(separator)?;
    if member.is_empty() || member.contains(separator) {
        return None;
    }
    let name = written.rsplit(separator).next()?;
    match (o.language, name) {
        (Language::Rust, "Self" | "self" | "crate" | "super") | (Language::Python, "self" | "cls") => return None,
        _ => {}
    }
    identifier(name).then_some((name, written, separator))
}

fn identifier(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c == '_' || c.is_alphabetic())
        && chars.all(|c| c == '_' || c.is_alphanumeric())
}

fn owner_id(r: &ResolvedRef, name: &str, ctx: &dyn ResolutionContext) -> Option<String> {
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

pub(crate) fn owner_type_call_edges(resolved: &[ResolvedRef], ctx: &dyn ResolutionContext) -> Vec<Edge> {
    let mut seen = HashSet::new();
    let mut edges = Vec::new();
    for r in resolved {
        let o = &r.original;
        let Some((name, written, separator)) = receiver(o) else {
            continue;
        };
        let Some(id) = owner_id(r, name, ctx) else { continue };
        if id == r.target_node_id || id == o.from_node_id {
            continue;
        }
        if seen.insert((&o.from_node_id, id.clone(), o.line, o.column)) {
            let (line, column) = type_name_position(o, written, separator, ctx);
            edges.push(type_reference_edge(r, &id, line, column));
        }
    }
    edges
}
